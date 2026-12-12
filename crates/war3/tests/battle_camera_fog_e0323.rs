//! E-0323 镜头（Camera 37）＋战争迷雾/可见性（Fog/Visibility 24）＝61 名 native 契约 C1–C5 验收套件
//! （2026-12-03 C2-W 纯消费写码窗，battle R66；零 REA job、零 War3.exe 启动/attach）。
//!
//! 覆盖：
//! - C1 证据锚与 61 名权威表：静态/真字节摘要及双探针 LF SHA-256、`PASS=35 FAIL=0` / `PASS=72 FAIL=0`、
//!   `CAM_37_VA_SHA1` / `FOG_24_VA_SHA1` / `ALL_61_VA_SHA1` 与 `NATIVE_TABLE` 三方互证；
//! - C2 镜头真字节对拍 A1.1–A4.10 & A6.1–A6.5（41 条）；
//! - C3 `CCameraSetup`（`+cst`）真字节对拍 A5.1–A5.10（含 K-3 ROLL(4) 误读 FOV(3) `+0xe0` 时长怪癖）；
//! - C4 `CFogOfWarMap` 真字节对拍 B1.1–B4.6（坐标向零截断/半开矩形/R=0..5+角裁剪/4×3 矩阵/共享视野/中立 0xf000）；
//! - C5 `CFogModifier`（`+fgm`）/场景雾/战役按钮真字节对拍 B5.1–B5.7、E-0319 句柄对接、61 名桥全覆。

mod common;

use std::collections::BTreeSet;
use std::f32::consts::PI;
use std::path::Path;

use war3::jass::{slot_kind, NATIVE_TABLE};
use war3::mapload::sha1;
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::{TickExecCore, PLAYER_HANDLE_BASE};
use war3::world_runtime::camera_fog::camera::{
    shortest_arc_diff, wrap_angle_0_2pi, wrap_angle_6f3426a0_quirk, CameraFieldTween,
    CameraPanEvent, DUR_EPS,
};
use war3::world_runtime::camera_fog::camera_setup::CAMERA_SETUP_DEFAULT_FIELDS;
use war3::world_runtime::camera_fog::fog_map::{
    FogOfWarGrid, TerrainFogSlotWrite, TerrainFogState, FOG_STATE_FOGGED, FOG_STATE_MASKED,
    FOG_STATE_MATRIX_4X3, FOG_STATE_VISIBLE, NEUTRAL_VISIBLE_SENTINEL,
};
use war3::world_runtime::camera_fog::fog_modifier::FogModifierShape;
use war3::world_runtime::camera_fog::{
    CameraFogGroup, ALL_61_VA_SHA1, CAMERA_FOG_NATIVES, CAM_37_VA_SHA1, FOG_24_VA_SHA1,
};

const SHA_STATIC_SUMMARY: &str = "2e7feffdfadafcd2970f173c3972cbc6ffd9704b83e672637db29c5601aa7b86";
const SHA_EMU_SUMMARY: &str = "7fbf1c10d4435d530299f6247a18957f3459ddd88e028e1c4e744dc7327457df";
const SHA_STATIC_PROBE: &str = "50994c9d8c8433ab266376e34e498bf5f5dbf73212cf659dd5f2c94b96f0cd7a";
const SHA_EMU_PROBE: &str = "629b87c29381a488e471a1dfd2ba7c0e53a46002daa967e3abe62da5824bf813";

fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_evidence(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn hex_bytes(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_lf(bytes: &[u8]) -> String {
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    hex_bytes(&common::sha256(&lf))
}

fn si(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}
fn sr(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}
fn sb(v: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(v),
    }
}
fn sh(v: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: v,
    }
}
fn ss(id: i32) -> Slot {
    Slot {
        kind: slot_kind::STRING,
        value: id,
    }
}

fn call_ok(core: &mut TickExecCore, name: &str, args: &[Slot]) -> Slot {
    core.try_call(name, args)
        .unwrap_or_else(|e| panic!("{name} failed: {e:?}"))
}
fn call_i32(core: &mut TickExecCore, name: &str, args: &[Slot]) -> i32 {
    call_ok(core, name, args).value
}
fn call_f32(core: &mut TickExecCore, name: &str, args: &[Slot]) -> f32 {
    f32::from_bits(call_ok(core, name, args).value as u32)
}

fn assert_close(actual: f32, expected: f32, eps: f32, ctx: &str) {
    assert!(
        (actual - expected).abs() <= eps,
        "{ctx}: actual={actual} (0x{:08x}), expected={expected} (0x{:08x}), eps={eps}",
        actual.to_bits(),
        expected.to_bits()
    );
}

#[test]
fn c1_evidence_hashes_and_61_va_authority_table() {
    let static_bytes = read_evidence("evidence/summaries/e0323-camera-fog-static.txt");
    let emu_bytes = read_evidence("evidence/summaries/e0323-camera-fog-emu.txt");
    let static_probe = read_evidence("evidence/parsers/probe_e0323_camera_fog_static.py");
    let emu_probe = read_evidence("evidence/parsers/probe_e0323_camera_fog_emu.py");

    assert_eq!(sha256_lf(&static_bytes), SHA_STATIC_SUMMARY);
    assert_eq!(sha256_lf(&emu_bytes), SHA_EMU_SUMMARY);
    assert_eq!(sha256_lf(&static_probe), SHA_STATIC_PROBE);
    assert_eq!(sha256_lf(&emu_probe), SHA_EMU_PROBE);

    let static_text = String::from_utf8(static_bytes).unwrap();
    let emu_text = String::from_utf8(emu_bytes).unwrap();
    assert!(static_text.contains("[Summary] PASS=35 FAIL=0"));
    assert!(emu_text.contains("[Summary] PASS=72 FAIL=0"));

    assert_eq!(CAMERA_FOG_NATIVES.len(), 61);
    let cam: Vec<_> = CAMERA_FOG_NATIVES
        .iter()
        .filter(|s| s.group == CameraFogGroup::Camera)
        .collect();
    let fog: Vec<_> = CAMERA_FOG_NATIVES
        .iter()
        .filter(|s| s.group == CameraFogGroup::Fog)
        .collect();
    assert_eq!((cam.len(), fog.len()), (37, 24));

    let va_digest = |specs: &[&war3::world_runtime::camera_fog::CameraFogNativeSpec]| -> String {
        let joined = specs
            .iter()
            .map(|s| format!("{}:0x{:08x}:{}", s.name, s.fn_va, s.sig))
            .collect::<Vec<_>>()
            .join("\n");
        hex_bytes(&sha1(joined.as_bytes()))
    };
    let all: Vec<_> = CAMERA_FOG_NATIVES.iter().collect();
    assert_eq!(va_digest(&cam), CAM_37_VA_SHA1);
    assert_eq!(va_digest(&fog), FOG_24_VA_SHA1);
    assert_eq!(va_digest(&all), ALL_61_VA_SHA1);

    let mut seen = BTreeSet::new();
    for spec in CAMERA_FOG_NATIVES {
        assert!(seen.insert(spec.name), "重复名 {}", spec.name);
        let entry = NATIVE_TABLE.iter().find(|e| e.name == spec.name).unwrap();
        assert_eq!(entry.sig, spec.sig, "签名不符 {}", spec.name);
        assert_eq!(entry.fn_va, spec.fn_va, "VA 不符 {}", spec.name);
    }
}

#[test]
fn c2_camera_a1_a2_a3_a4_a6_true_byte_vectors() {
    let mut core = TickExecCore::new();

    // A1.1–A1.4: CameraSetSmoothingFactor 钳位 [0, 10]
    for (inp, exp) in [(-5.0, 0.0), (0.0, 0.0), (3.5, 3.5), (25.0, 10.0)] {
        call_ok(&mut core, "CameraSetSmoothingFactor", &[sr(inp)]);
        assert_close(
            core.camera_fog().camera.smoothing_factor,
            exp,
            1e-6,
            "A1 smooth",
        );
    }

    // A2.1–A2.6: SourceNoise / TargetNoise 缩放与 0 阈值关闭
    call_ok(&mut core, "CameraSetSourceNoise", &[sr(10.0), sr(2.0)]);
    assert!(core.camera_fog().camera.source_noise.enabled);
    assert!(!core.camera_fog().camera.source_noise.vert_only);
    assert_eq!(
        core.camera_fog().camera.source_noise.mag_scaled,
        [-10.0, 2.5, -2.5, 10.0]
    );
    assert_eq!(
        core.camera_fog().camera.source_noise.vel_scaled,
        [1.6, 2.0, 0.02, 0.02]
    );

    call_ok(
        &mut core,
        "CameraSetSourceNoiseEx",
        &[sr(10.0), sr(2.0), sb(true)],
    );
    assert!(core.camera_fog().camera.source_noise.vert_only);
    call_ok(&mut core, "CameraSetSourceNoise", &[sr(0.0), sr(2.0)]);
    assert!(!core.camera_fog().camera.source_noise.enabled);

    call_ok(&mut core, "CameraSetTargetNoise", &[sr(8.0), sr(5.0)]);
    assert!(core.camera_fog().camera.target_noise.enabled);
    assert!(!core.camera_fog().camera.target_noise.vert_only);
    assert_eq!(
        core.camera_fog().camera.target_noise.mag_scaled,
        [-8.0, 2.0, -2.0, 8.0]
    );
    call_ok(
        &mut core,
        "CameraSetTargetNoiseEx",
        &[sr(8.0), sr(5.0), sb(true)],
    );
    assert!(core.camera_fog().camera.target_noise.vert_only);
    call_ok(&mut core, "CameraSetTargetNoise", &[sr(0.0), sr(5.0)]);
    assert!(!core.camera_fog().camera.target_noise.enabled);

    // A3.1–A3.6: FUN_6f3426a0 原版怪癖、FUN_6f045760、FUN_6f11fe70 最短弧
    assert_close(
        wrap_angle_6f3426a0_quirk(7.0),
        7.0,
        1e-6,
        "A3.1 >=+2pi unwrapped",
    );
    assert_close(
        wrap_angle_6f3426a0_quirk(-7.0),
        -0.7168145,
        1e-5,
        "A3.2 <-2pi wrapped",
    );
    assert_close(wrap_angle_0_2pi(-0.5), 5.7831855, 1e-5, "A3.3 wrap(-0.5)");
    assert_close(wrap_angle_0_2pi(7.5), 1.2168145, 1e-5, "A3.4 wrap(7.5)");
    assert_close(
        shortest_arc_diff(0.1, 6.2),
        -0.1831856,
        1e-5,
        "A3.5 shortest arc -",
    );
    assert_close(
        shortest_arc_diff(6.2, 0.1),
        0.1831861,
        1e-5,
        "A3.6 shortest arc +",
    );

    // A4.1–A4.10: SetCameraField / AdjustCameraField / GetCameraField
    assert_eq!(DUR_EPS, 0.001);
    call_ok(&mut core, "SetCameraField", &[si(0), sr(2000.0), sr(0.0)]);
    assert_close(
        call_f32(&mut core, "GetCameraField", &[si(0)]),
        2000.0,
        1e-5,
        "A4.1",
    );

    call_ok(&mut core, "SetCameraField", &[si(2), sr(304.0), sr(0.0)]);
    assert_close(
        call_f32(&mut core, "GetCameraField", &[si(2)]),
        5.305801,
        1e-5,
        "A4.2",
    );

    call_ok(&mut core, "SetCameraField", &[si(5), sr(450.0), sr(0.0)]);
    assert_close(
        call_f32(&mut core, "GetCameraField", &[si(5)]),
        PI * 0.5,
        1e-5,
        "A4.3",
    );

    core.camera_fog_mut().camera.active_tweens.clear();
    call_ok(&mut core, "SetCameraField", &[si(0), sr(2500.0), sr(2.0)]);
    assert_eq!(
        core.camera_fog().camera.active_tweens,
        vec![CameraFieldTween {
            field: 0,
            duration: 2.0,
            rate: 250.0,
            elapsed: 0.0
        }]
    );

    call_ok(&mut core, "SetCameraField", &[si(5), sr(10.0), sr(0.0)]);
    core.camera_fog_mut().camera.active_tweens.clear();
    call_ok(&mut core, "SetCameraField", &[si(5), sr(350.0), sr(2.0)]);
    let tw45 = core.camera_fog().camera.active_tweens[0];
    assert_eq!((tw45.field, tw45.duration), (5, 2.0));
    assert_close(
        tw45.rate,
        -10.0_f32.to_radians(),
        1e-5,
        "A4.5 rate -10deg/s",
    );

    // A4.6: dur = -1.0 -> |-1.0| >= 0.001 进补间分支
    core.camera_fog_mut().camera.active_tweens.clear();
    call_ok(&mut core, "SetCameraField", &[si(0), sr(1800.0), sr(-1.0)]);
    assert_eq!(
        core.camera_fog().camera.active_tweens,
        vec![CameraFieldTween {
            field: 0,
            duration: -1.0,
            rate: 200.0,
            elapsed: 0.0
        }]
    );

    // A4.7: dur = 0.0005 -> |dur| < 0.001 立即写入
    call_ok(
        &mut core,
        "SetCameraField",
        &[si(0), sr(1800.0), sr(0.0005)],
    );
    assert_close(
        call_f32(&mut core, "GetCameraField", &[si(0)]),
        1800.0,
        1e-5,
        "A4.7",
    );

    // A4.8 & A4.9: AdjustCameraField 立即与补间
    call_ok(&mut core, "SetCameraField", &[si(2), sr(300.0), sr(0.0)]);
    call_ok(&mut core, "AdjustCameraField", &[si(2), sr(10.0), sr(0.0)]);
    assert_close(
        call_f32(&mut core, "GetCameraField", &[si(2)]),
        5.410521,
        1e-5,
        "A4.8",
    );
    core.camera_fog_mut().camera.active_tweens.clear();
    call_ok(&mut core, "AdjustCameraField", &[si(1), sr(500.0), sr(2.5)]);
    assert_eq!(
        core.camera_fog().camera.active_tweens,
        vec![CameraFieldTween {
            field: 1,
            duration: 2.5,
            rate: 200.0,
            elapsed: 0.0
        }]
    );

    // A4.10: GetCameraField(99) -> 0.0f
    assert_eq!(call_f32(&mut core, "GetCameraField", &[si(99)]), 0.0);

    // A6.1: StopCamera 取消 pan + 10 字段 [1,7,3,4,5,2,0,6,8,9]
    core.camera_fog_mut().camera.canceled_fields.clear();
    call_ok(&mut core, "StopCamera", &[]);
    assert_eq!(
        core.camera_fog().camera.canceled_fields,
        vec![1, 7, 3, 4, 5, 2, 0, 6, 8, 9]
    );
    assert!(core.camera_fog().camera.active_tweens.is_empty());

    // A6.4 & A6.5: SetCameraTargetController(null) 保旧 vs clear_controller 清三域
    let u = call_i32(
        &mut core,
        "CreateUnit",
        &[
            sh(PLAYER_HANDLE_BASE),
            si(i32::from_be_bytes(*b"hfoo")),
            sr(10.0),
            sr(20.0),
            sr(0.0),
        ],
    );
    call_ok(
        &mut core,
        "SetCameraTargetController",
        &[sh(u), sr(15.0), sr(-25.0), sb(true)],
    );
    assert_eq!(core.camera_fog().camera.locked_unit, u);
    assert!(core.camera_fog().camera.orient_follow);
    assert!(core.camera_fog().camera.controller_active);
    call_ok(
        &mut core,
        "SetCameraTargetController",
        &[sh(0), sr(99.0), sr(99.0), sb(false)],
    );
    call_ok(
        &mut core,
        "SetCameraOrientController",
        &[sh(0), sr(99.0), sr(99.0)],
    );
    assert_eq!(core.camera_fog().camera.locked_unit, u);
    assert!(core.camera_fog().camera.orient_follow);
    assert!(core.camera_fog().camera.controller_active);
    core.camera_fog_mut().camera.clear_controller();
    assert_eq!(core.camera_fog().camera.locked_unit, 0);
    assert!(!core.camera_fog().camera.orient_follow);
    assert!(!core.camera_fog().camera.controller_active);

    // A6.2: ResetToGameCamera(0) 清噪声/缩放/预设并恢复默认字段
    call_ok(&mut core, "CameraSetSourceNoise", &[sr(10.0), sr(2.0)]);
    call_ok(&mut core, "ResetToGameCamera", &[sr(0.0)]);
    assert!(!core.camera_fog().camera.source_noise.enabled);
    assert_close(
        call_f32(&mut core, "GetCameraField", &[si(0)]),
        1650.0,
        1e-4,
        "A6.2 dist",
    );
    assert_close(
        call_f32(&mut core, "GetCameraField", &[si(1)]),
        5000.0,
        1e-4,
        "A6.2 farz",
    );
    assert_close(
        call_f32(&mut core, "GetCameraField", &[si(2)]),
        304.0_f32.to_radians(),
        1e-5,
        "A6.2 aoa",
    );
    assert_close(
        call_f32(&mut core, "GetCameraField", &[si(3)]),
        70.0_f32.to_radians(),
        1e-5,
        "A6.2 fov",
    );
    assert_close(
        call_f32(&mut core, "GetCameraField", &[si(5)]),
        90.0_f32.to_radians(),
        1e-5,
        "A6.2 rot",
    );

    // A6.3: Eye/Target slot 7/8 与 Loc
    core.camera_fog_mut().camera.eye_slot7_override = Some([11.0, 22.0, 33.0]);
    core.camera_fog_mut().camera.target_slot8_override = Some([44.0, 55.0, 66.0]);
    assert_eq!(call_f32(&mut core, "GetCameraEyePositionX", &[]), 11.0);
    assert_eq!(call_f32(&mut core, "GetCameraEyePositionY", &[]), 22.0);
    assert_eq!(call_f32(&mut core, "GetCameraEyePositionZ", &[]), 33.0);
    assert_eq!(call_f32(&mut core, "GetCameraTargetPositionX", &[]), 44.0);
    assert_eq!(call_f32(&mut core, "GetCameraTargetPositionY", &[]), 55.0);
    assert_eq!(call_f32(&mut core, "GetCameraTargetPositionZ", &[]), 66.0);
    let eye_loc = call_i32(&mut core, "GetCameraEyePositionLoc", &[]);
    let tgt_loc = call_i32(&mut core, "GetCameraTargetPositionLoc", &[]);
    assert_eq!(core.locations().get(&eye_loc).unwrap().x, 11.0);
    assert_eq!(core.locations().get(&tgt_loc).unwrap().y, 55.0);

    // 过场镜头 & 旋转模式
    core.set_literal_strings(&["Cameras\\Intro.mdl".to_string()]);
    call_ok(&mut core, "SetCinematicCamera", &[ss(0)]);
    assert_eq!(core.camera_fog().camera.mode, 1);
    assert_eq!(
        core.camera_fog().camera.cinematic_model.as_deref(),
        Some("Cameras\\Intro.mdl")
    );

    call_ok(
        &mut core,
        "SetCameraRotateMode",
        &[sr(100.0), sr(200.0), sr(1.5), sr(4.0)],
    );
    let rm = core.camera_fog().camera.rotate_mode.unwrap();
    // CAM-EV3 ③ 定谳重构：arg3=角速率 rad/s（rate_rad_per_sec，原 sweep_rad
    // 字段名勘正）、arg4=duration；角载体清 0＋双偏移捕获（target(0,0,0)−
    // center=(−100,−200,0)）。
    assert_eq!(
        (
            rm.center_x,
            rm.center_y,
            rm.rate_rad_per_sec,
            rm.duration,
            rm.angle_rad,
            rm.elapsed
        ),
        (100.0, 200.0, 1.5, 4.0, 0.0, 0.0)
    );
    // 捕获语义（CAM-EV3 ③）：本调用点 target=(44,55,66)（向量序前段
    // SetCameraTargetController/Pan 链已写入）→ offset=(44,55,66)−(100,200,0)。
    assert_eq!(rm.target_offset, [-56.0, -145.0, 66.0]);
}

#[test]
fn c3_camera_setup_a5_1_to_a5_10_roll_quirk_and_null_gates() {
    let mut core = TickExecCore::new();

    // A5.1: 8 默认字段（原始度数）
    let cs = call_i32(&mut core, "CreateCameraSetup", &[]);
    assert_ne!(cs, 0);
    for (fid, &exp) in CAMERA_SETUP_DEFAULT_FIELDS.iter().enumerate() {
        assert_close(
            call_f32(&mut core, "CameraSetupGetField", &[sh(cs), si(fid as i32)]),
            exp,
            1e-5,
            "A5.1 default",
        );
    }

    // A5.2 & A5.3: 存原始度数与对应时长槽
    call_ok(
        &mut core,
        "CameraSetupSetField",
        &[sh(cs), si(2), sr(315.0), sr(1.5)],
    );
    assert_close(
        call_f32(&mut core, "CameraSetupGetField", &[sh(cs), si(2)]),
        315.0,
        1e-5,
        "A5.2 val",
    );
    assert_close(
        core.camera_fog().camera_setup(cs).unwrap().field_durations[2],
        1.5,
        1e-6,
        "A5.2 dur",
    );

    call_ok(
        &mut core,
        "CameraSetupSetField",
        &[sh(cs), si(3), sr(75.0), sr(0.75)],
    );
    call_ok(
        &mut core,
        "CameraSetupSetField",
        &[sh(cs), si(4), sr(15.0), sr(3.25)],
    );
    assert_close(
        core.camera_fog().camera_setup(cs).unwrap().field_durations[4],
        3.25,
        1e-6,
        "A5.3 dur",
    );

    // A5.4: CameraSetupApply(0,0) K-3 原版怪癖——ROLL(4) 读 FOV 时长槽 +0xe0 = 0.75，非 3.25！
    core.camera_fog_mut().camera.set_field_log.clear();
    call_ok(
        &mut core,
        "CameraSetupApply",
        &[sh(cs), sb(false), sb(false)],
    );
    let roll_call = core
        .camera_fog()
        .camera
        .set_field_log
        .iter()
        .copied()
        .find(|&(f, _, _, _)| f == 4)
        .unwrap();
    assert_eq!(roll_call, (4, 15.0, 0.75, true));

    // A5.5: CameraSetupApplyForceDuration(0, 4.0) 强制 8 字段均用 dur=4.0
    core.camera_fog_mut().camera.set_field_log.clear();
    call_ok(
        &mut core,
        "CameraSetupApplyForceDuration",
        &[sh(cs), sb(false), sr(4.0)],
    );
    assert_eq!(core.camera_fog().camera.set_field_log.len(), 8);
    assert!(core
        .camera_fog()
        .camera
        .set_field_log
        .iter()
        .all(|&(_, _, d, _)| (d - 4.0).abs() < 1e-6));

    // A5.7 & A5.6: SetDestPosition(128, -256, 1.25) + ApplyWithZ(250) + ApplyForceDurationWithZ
    call_ok(
        &mut core,
        "CameraSetupSetDestPosition",
        &[sh(cs), sr(128.0), sr(-256.0), sr(1.25)],
    );
    assert_eq!(
        call_f32(&mut core, "CameraSetupGetDestPositionX", &[sh(cs)]),
        128.0
    );
    assert_eq!(
        call_f32(&mut core, "CameraSetupGetDestPositionY", &[sh(cs)]),
        -256.0
    );
    let dest_loc = call_i32(&mut core, "CameraSetupGetDestPositionLoc", &[sh(cs)]);
    assert_eq!(core.locations().get(&dest_loc).unwrap().x, 128.0);
    assert_eq!(core.locations().get(&dest_loc).unwrap().y, -256.0);

    core.camera_fog_mut().camera.pan_events.clear();
    call_ok(&mut core, "CameraSetupApplyWithZ", &[sh(cs), sr(250.0)]);
    assert_eq!(
        core.camera_fog().camera.pan_events,
        vec![CameraPanEvent {
            timed: true,
            x: 128.0,
            y: -256.0,
            duration: 1.25,
            z_offset: Some(250.0)
        }]
    );
    call_ok(
        &mut core,
        "CameraSetupApplyForceDurationWithZ",
        &[sh(cs), sr(90.0), sr(2.0)],
    );
    assert_eq!(
        *core.camera_fog().camera.pan_events.last().unwrap(),
        CameraPanEvent {
            timed: true,
            x: 128.0,
            y: -256.0,
            duration: 2.0,
            z_offset: Some(90.0)
        }
    );

    // A5.8–A5.10: null camerasetup 句柄门
    call_ok(&mut core, "CameraSetupApply", &[sh(0), sb(true), sb(true)]);
    call_ok(
        &mut core,
        "CameraSetupSetField",
        &[sh(0), si(0), sr(1000.0), sr(1.0)],
    );
    call_ok(
        &mut core,
        "CameraSetupSetDestPosition",
        &[sh(0), sr(1.0), sr(2.0), sr(1.0)],
    );
    assert_eq!(
        call_f32(&mut core, "CameraSetupGetDestPositionX", &[sh(0)]),
        0.0
    );
    assert_eq!(
        call_f32(&mut core, "CameraSetupGetDestPositionY", &[sh(0)]),
        0.0
    );
    assert_eq!(
        call_f32(&mut core, "CameraSetupGetField", &[sh(0), si(0)]),
        0.0
    );
    assert_eq!(
        call_i32(&mut core, "CameraSetupGetDestPositionLoc", &[sh(0)]),
        0
    );
}

#[test]
fn c4_fog_map_b1_to_b4_true_byte_vectors() {
    let mut g = FogOfWarGrid::new_default();

    // B1.1–B1.5: FUN_6f1ce680 向零截断 + 钳位
    assert_eq!(g.world_to_cell(-4096.0, -4096.0), (0, 0));
    assert_eq!(g.world_to_cell(0.0, 0.0), (32, 32));
    assert_eq!(g.world_to_cell(127.9, -128.1), (32, 30));
    assert_eq!(g.world_to_cell(-99999.0, -99999.0), (0, 0));
    assert_eq!(g.world_to_cell(99999.0, 99999.0), (63, 63));

    let vis_cells = |grid: &FogOfWarGrid, pmask: u16| -> Vec<(i32, i32)> {
        let mut out = Vec::new();
        for c in 0..grid.width {
            for r in 0..grid.height {
                if (grid.visible_plane[r * grid.stride + c] & pmask) != 0 {
                    out.push((c as i32, r as i32));
                }
            }
        }
        out
    };
    let unmasked_cells = |grid: &FogOfWarGrid, pmask: u16| -> usize {
        (0..grid.height)
            .flat_map(|r| (0..grid.width).map(move |c| (c, r)))
            .filter(|&(c, r)| (grid.masked_plane[r * grid.stride + c] & pmask) == 0)
            .count()
    };

    // B2.1–B2.6: 半开矩形核 [2,5)x[3,6)=9、FOG、MASK、多玩家隔离、SSE2 宽路径=40、OOB 钳 3969
    g.write_rect_cells(FOG_STATE_VISIBLE, 1, 2, 3, 5, 6);
    assert_eq!(vis_cells(&g, 1).len(), 9); // B2.1
    g.write_rect_cells(FOG_STATE_FOGGED, 1, 3, 4, 5, 6);
    assert_eq!(vis_cells(&g, 1).len(), 5); // B2.2
    assert_eq!(unmasked_cells(&g, 1), 9);
    g.write_rect_cells(FOG_STATE_MASKED, 1, 2, 3, 4, 5);
    assert_eq!(unmasked_cells(&g, 1), 5); // B2.3
    g.write_rect_cells(FOG_STATE_VISIBLE, 1 << 2, 2, 3, 5, 6);
    assert_eq!(vis_cells(&g, 1 << 2).len(), 9); // B2.4 p2 不破坏 p0
    assert_eq!(unmasked_cells(&g, 1), 5);

    g.reset_planes(0xffff, 0);
    g.write_rect_cells(FOG_STATE_VISIBLE, 1, 5, 10, 25, 12);
    assert_eq!(vis_cells(&g, 1).len(), 40); // B2.5
    g.reset_planes(0xffff, 0);
    g.write_rect_cells(FOG_STATE_VISIBLE, 1, -10, -10, 100, 100);
    assert_eq!(vis_cells(&g, 1).len(), 3969); // B2.6 [0,63)x[0,63)

    // B3.1–B3.6: 圆域核 R=0/1/2/3/5 + 角裁剪 (1,1) R=4 -> 28
    g.reset_planes(0xffff, 0);
    g.set_fog_state_radius(FOG_STATE_VISIBLE, 1, 0.0, 0.0, 64.0);
    assert_eq!(vis_cells(&g, 1).len(), 0); // B3.1

    g.set_fog_state_radius(FOG_STATE_VISIBLE, 1, 0.0, 0.0, 128.0);
    assert_eq!(
        vis_cells(&g, 1),
        vec![(31, 31), (31, 32), (32, 31), (32, 32)]
    ); // B3.2

    g.reset_planes(0xffff, 0);
    g.set_fog_state_radius(FOG_STATE_VISIBLE, 1, 0.0, 0.0, 256.0);
    assert_eq!(
        vis_cells(&g, 1),
        vec![
            (30, 32),
            (31, 31),
            (31, 32),
            (32, 30),
            (32, 31),
            (32, 32),
            (32, 34),
            (34, 32)
        ]
    ); // B3.3

    g.reset_planes(0xffff, 0);
    g.set_fog_state_radius(FOG_STATE_VISIBLE, 1, 0.0, 0.0, 384.0);
    assert_eq!(vis_cells(&g, 1).len(), 34); // B3.4 R=3

    g.reset_planes(0x0000, 0xffff);
    g.set_fog_state_radius(FOG_STATE_MASKED, 1, 0.0, 0.0, 640.0);
    let masked_cnt = (0..g.height)
        .flat_map(|r| (0..g.width).map(move |c| (c, r)))
        .filter(|&(c, r)| (g.masked_plane[r * g.stride + c] & 1) != 0)
        .count();
    assert_eq!(masked_cnt, 92); // B3.5 R=5 MASKED=1 -> 92 格

    g.reset_planes(0xffff, 0);
    g.set_fog_state_radius(
        FOG_STATE_VISIBLE,
        1,
        -4096.0 + 128.0,
        -4096.0 + 128.0,
        512.0,
    );
    assert_eq!(vis_cells(&g, 1).len(), 28); // B3.6 (1,1) R=4 -> 28 格

    // B4.1: 4×3 矩阵 12 格 + B4.5 共享视野 + B4.6 中立 0xf000
    for mask_en in [false, true] {
        for fog_en in [false, true] {
            g.fog_mask_enabled = mask_en;
            g.fog_enabled = fog_en;
            let row = usize::from(mask_en) + 2 * usize::from(fog_en);
            assert_eq!(g.eval_state_words(1, 0, 1), FOG_STATE_MATRIX_4X3[row][0]);
            assert_eq!(g.eval_state_words(0, 0, 1), FOG_STATE_MATRIX_4X3[row][1]);
            assert_eq!(
                g.eval_state_words(0, 0xffff, 1),
                FOG_STATE_MATRIX_4X3[row][2]
            );
        }
    }
    g.fog_mask_enabled = true;
    g.fog_enabled = true;
    g.shared_vision_masks[0] = 0x0003;
    assert_eq!(g.player_vision_mask(0, false), 0x0001); // B4.5
    assert_eq!(g.player_vision_mask(0, true), 0x0003);
    assert_eq!(NEUTRAL_VISIBLE_SENTINEL, 0xf000);
    assert_eq!(g.eval_state_words(0, 0xffff, 1 << 12), FOG_STATE_VISIBLE); // B4.6

    // B4.2–B4.4: 经 JASS 桥验 SetFogStateRect / Is*ToPlayer / IsLocation* / IsUnit*
    let mut core = TickExecCore::new();
    let p0 = sh(PLAYER_HANDLE_BASE);
    let r_h = call_i32(&mut core, "Rect", &[sr(0.0), sr(0.0), sr(512.0), sr(512.0)]);
    call_ok(
        &mut core,
        "SetFogStateRect",
        &[p0, si(4), sh(r_h), sb(false)],
    );
    assert_eq!(
        call_i32(&mut core, "IsVisibleToPlayer", &[sr(128.0), sr(128.0), p0]),
        1
    );
    assert_eq!(
        call_i32(&mut core, "IsFoggedToPlayer", &[sr(128.0), sr(128.0), p0]),
        0
    );
    assert!(!core
        .camera_fog()
        .fog_map
        .is_masked_to_player(128.0, 128.0, 0));

    call_ok(
        &mut core,
        "SetFogStateRect",
        &[p0, si(2), sh(r_h), sb(false)],
    );
    assert_eq!(
        call_i32(&mut core, "IsVisibleToPlayer", &[sr(128.0), sr(128.0), p0]),
        0
    );
    assert_eq!(
        call_i32(&mut core, "IsFoggedToPlayer", &[sr(128.0), sr(128.0), p0]),
        1
    );

    let loc_m = call_i32(&mut core, "Location", &[sr(-2000.0), sr(-2000.0)]);
    assert_eq!(
        call_i32(&mut core, "IsLocationVisibleToPlayer", &[sh(loc_m), p0]),
        0
    );
    assert_eq!(
        call_i32(&mut core, "IsLocationFoggedToPlayer", &[sh(loc_m), p0]),
        0
    );
    assert!(core
        .camera_fog()
        .fog_map
        .is_masked_to_player(-2000.0, -2000.0, 0));

    let u = call_i32(
        &mut core,
        "CreateUnit",
        &[
            p0,
            si(i32::from_be_bytes(*b"hfoo")),
            sr(128.0),
            sr(128.0),
            sr(0.0),
        ],
    );
    assert_eq!(call_i32(&mut core, "IsUnitFogged", &[sh(u), p0]), 1);
    assert_eq!(call_i32(&mut core, "IsUnitVisible", &[sh(u), p0]), 0);
}

#[test]
fn c5_fog_modifier_b5_terrain_fog_campaign_and_e0319_interop() {
    let mut core = TickExecCore::new();
    let p0 = sh(PLAYER_HANDLE_BASE);

    // B5.1 & B5.2: CreateFogModifierRect flags=0x18c -> Start 0x1cc -> Stop 0x18c
    let rect_h = call_i32(&mut core, "Rect", &[sr(0.0), sr(0.0), sr(512.0), sr(512.0)]);
    let fm_rect = call_i32(
        &mut core,
        "CreateFogModifierRect",
        &[p0, si(4), sh(rect_h), sb(true), sb(true)],
    );
    assert_eq!(
        core.camera_fog().fog_modifier(fm_rect).unwrap().flags,
        0x18c
    );
    assert_eq!(
        core.camera_fog().fog_modifier(fm_rect).unwrap().shape,
        FogModifierShape::Rect {
            rect4: [0.0, 0.0, 512.0, 512.0]
        }
    );
    call_ok(&mut core, "FogModifierStart", &[sh(fm_rect)]);
    assert_eq!(
        core.camera_fog().fog_modifier(fm_rect).unwrap().flags,
        0x1cc
    );
    call_ok(&mut core, "FogModifierStop", &[sh(fm_rect)]);
    assert_eq!(
        core.camera_fog().fog_modifier(fm_rect).unwrap().flags,
        0x18c
    );

    // B5.3: CreateFogModifierRadius flags=0x112 & center=(50,75,0)
    let fm_rad = call_i32(
        &mut core,
        "CreateFogModifierRadius",
        &[
            p0,
            si(2),
            sr(50.0),
            sr(75.0),
            sr(256.0),
            sb(false),
            sb(true),
        ],
    );
    let m_rad = core.camera_fog().fog_modifier(fm_rad).unwrap();
    assert_eq!(m_rad.flags, 0x112);
    assert_eq!(
        m_rad.shape,
        FogModifierShape::Radius {
            center: [50.0, 75.0, 0.0],
            radius: 256.0
        }
    );

    // E-0319 对接：FogState(tag=6)、FogModifier(tag=1 + destroy 存活门)、CameraSetup(tag=1)
    let ht = call_i32(&mut core, "InitHashtable", &[]);
    call_ok(
        &mut core,
        "SaveFogStateHandle",
        &[sh(ht), si(1), si(1), sh(4)],
    );
    assert_eq!(
        call_i32(&mut core, "LoadFogStateHandle", &[sh(ht), si(1), si(1)]),
        4
    );
    call_ok(
        &mut core,
        "SaveFogModifierHandle",
        &[sh(ht), si(1), si(2), sh(fm_rect)],
    );
    assert_eq!(
        call_i32(&mut core, "LoadFogModifierHandle", &[sh(ht), si(1), si(2)]),
        fm_rect
    );
    call_ok(&mut core, "DestroyFogModifier", &[sh(fm_rect)]);
    assert_eq!(
        call_i32(&mut core, "LoadFogModifierHandle", &[sh(ht), si(1), si(2)]),
        0
    );

    // B5.4 & B5.5: FogEnable(0) 清 visible_plane 留 masked；FogMaskEnable(0) 留 masked；同步 IsFog*
    call_ok(&mut core, "FogEnable", &[sb(false)]);
    assert_eq!(call_i32(&mut core, "IsFogEnabled", &[]), 0);
    assert!(core
        .camera_fog()
        .fog_map
        .visible_plane
        .iter()
        .all(|&w| w == 0));
    call_ok(&mut core, "FogMaskEnable", &[sb(false)]);
    assert_eq!(call_i32(&mut core, "IsFogMaskEnabled", &[]), 0);
    assert!(core
        .camera_fog()
        .fog_map
        .masked_plane
        .iter()
        .any(|&w| w != 0));

    // B5.6: SetTerrainFogEx ARGB=0xffff7f00 & 5 槽 [1,3,4,2,0] + ResetTerrainFog + 空桩 + WorldFogBoundary
    assert_eq!(TerrainFogState::pack_rgb_argb(1.0, 0.5, 0.0), 0xffff_7f00);
    call_ok(
        &mut core,
        "SetTerrainFogEx",
        &[
            si(0),
            sr(1000.0),
            sr(5000.0),
            sr(0.5),
            sr(1.0),
            sr(0.5),
            sr(0.0),
        ],
    );
    assert_eq!(
        core.camera_fog().terrain_fog.write_log,
        vec![
            TerrainFogSlotWrite::Int(1, 0),
            TerrainFogSlotWrite::F32(3, 1000.0),
            TerrainFogSlotWrite::F32(4, 5000.0),
            TerrainFogSlotWrite::F32(2, 0.5),
            TerrainFogSlotWrite::Color(0, 0xffff_7f00),
        ]
    );
    call_ok(&mut core, "ResetTerrainFog", &[]);
    call_ok(
        &mut core,
        "SetTerrainFog",
        &[sr(1.0), sr(2.0), sr(3.0), sr(4.0), sr(5.0)],
    );
    call_ok(
        &mut core,
        "SetUnitFog",
        &[sr(1.0), sr(2.0), sr(3.0), sr(4.0), sr(5.0)],
    );
    call_ok(&mut core, "EnableWorldFogBoundary", &[sb(false)]);
    assert!(!core.camera_fog().world_fog_boundary);

    // B5.7: Fog null 句柄门 + CustomCampaignButtonVisible
    assert_eq!(
        call_i32(
            &mut core,
            "CreateFogModifierRect",
            &[sh(0), si(4), sh(0), sb(false), sb(false)]
        ),
        0
    );
    assert_eq!(
        call_i32(
            &mut core,
            "CreateFogModifierRadius",
            &[
                sh(0),
                si(4),
                sr(0.0),
                sr(0.0),
                sr(128.0),
                sb(false),
                sb(false)
            ]
        ),
        0
    );
    assert_eq!(
        call_i32(
            &mut core,
            "CreateFogModifierRadiusLoc",
            &[sh(0), si(4), sh(0), sr(128.0), sb(false), sb(false)]
        ),
        0
    );
    call_ok(&mut core, "DestroyFogModifier", &[sh(0)]);
    call_ok(&mut core, "FogModifierStart", &[sh(0)]);
    call_ok(&mut core, "FogModifierStop", &[sh(0)]);
    assert_eq!(
        call_i32(&mut core, "IsFoggedToPlayer", &[sr(0.0), sr(0.0), sh(0)]),
        0
    );
    assert_eq!(
        call_i32(&mut core, "IsLocationVisibleToPlayer", &[sh(0), sh(0)]),
        0
    );
    // 无战役上下文返 false / no-op；开启战役上下文后正常读写
    call_ok(
        &mut core,
        "SetCustomCampaignButtonVisible",
        &[si(5), sb(true)],
    );
    assert_eq!(
        call_i32(&mut core, "GetCustomCampaignButtonVisible", &[si(5)]),
        0
    );
    core.camera_fog_mut().has_campaign_context = true;
    call_ok(
        &mut core,
        "SetCustomCampaignButtonVisible",
        &[si(5), sb(true)],
    );
    assert_eq!(
        call_i32(&mut core, "GetCustomCampaignButtonVisible", &[si(5)]),
        1
    );
    assert_eq!(
        call_i32(&mut core, "GetCustomCampaignButtonVisible", &[si(99)]),
        0
    );
}

#[test]
fn c1_all_61_natives_bridge_reachable() {
    let mut core = TickExecCore::new();
    for spec in CAMERA_FOG_NATIVES {
        let res = core.try_call(spec.name, &[]);
        assert!(
            res.is_ok(),
            "E-0323 {} 空参探针应返回 Ok，实际 {:?}",
            spec.name,
            res
        );
    }
}
