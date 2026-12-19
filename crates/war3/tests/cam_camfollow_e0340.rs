//! E-0340:564 FUN_6f34dae0 门链消费→PanCameraTo 产品面直连验收套件
//! （BATTLE-CAMFOLLOW-W 2026-12-20，battle 台账 R584；消费窗零 REA job）。
//!
//! 权威面：`docs/evidence/e0340.md:564`（FUN_6f34dae0 146B/9blk 五门链＋
//! FUN_6f666d50 位置读〔E-0254 事实D join〕＋getter FUN_6f34da20＋提交
//! FUN_6f346440；同段 FUN_6f34daa0＝PanCameraTo 核心）；`docs/evidence/
//! e0328.md` R583 消费注记（camera_follow_gate/on_hit 单源承载契约＋沿留③
//! 「相机跟随 pan 实际直连（camstate 消费面·drag_scroll 式）＝整合窗」）；
//! `docs/evidence/e0213.md` P2 摄像机刀 FUN_6f344420 转录面（常速 3000 u/s·
//! duration=dist/3000·dist<0.001 即时落位 vec z=0）。
//!
//! 验收向量＝e0340:564 行文字钉＋手算二元精确数值（3000/3000=1.0、
//! velocity=dx/duration、dist<0.001 Settled——f32 零舍入，任务记录
//! `.zcode/plans/battle-camfollow-w-20261220.md` §二钉定）；模型来源＝
//! `game_input/ctrlgroup.rs`（R583 门链/消费面单源）＋`camstate/camera.rs`
//! （GameCamera::pan_instant＝FUN_6f344420 转录）；钉值机械引用／直连面
//! 只做回调绑定不重转录；零 War3.exe 启动/attach、零视觉判读、零取证探针。
//! `--nocapture` 输出 `CAMFOLLOW` 行。

#![allow(dead_code)]

mod common;

use std::path::{Path, PathBuf};

use common::sha256;
use war3::camstate::{
    follow_pan_on_hit, follow_va, CameraFollowApply, GameCamera, PanMotion, PanOutcome,
};
use war3::game_input::ctrlgroup::{
    camera_follow_gate, camera_follow_on_hit, CameraFollowGateReadings,
};
use war3::pe::PeImage;

const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo_root 解析")
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn load_game_dll() -> Option<PeImage<'static>> {
    let path = repo_root().join("testdata/WarcraftIIIFrozenThrone/Game.dll");
    if !path.exists() {
        eprintln!("SKIP_ENV: corpus missing: {}", path.display());
        return None;
    }
    let data = std::fs::read(&path).expect("Game.dll 读取失败");
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll sha256 身份门"
    );
    let leaked: &'static [u8] = Box::leak(data.into_boxed_slice());
    Some(PeImage::parse(leaked).expect("Game.dll PE 解析"))
}

fn full_gate() -> CameraFollowGateReadings {
    CameraFollowGateReadings {
        camera_present: true,
        handle_resolved: true,
        is_live_agile: true,
        obj_active: true,
        vt100_nonzero: true,
    }
}

fn cam100() -> GameCamera {
    GameCamera::new([100.0, 200.0, 0.0], 0, 0, None)
}

// ===== 钉值区：e0340:564 行文字钉（VA 带）＋cam_mgr 跨带 join =====

#[test]
fn va_pins_match_e0340_line564() {
    assert_eq!(
        follow_va::FN_FOLLOW_BODY,
        0x6f34_dae0,
        "FUN_6f34dae0 跟随体 146B/9blk"
    );
    assert_eq!(
        follow_va::FN_PAN_CORE,
        0x6f34_daa0,
        "FUN_6f34daa0 PanCameraTo 核心 64B/3blk"
    );
    assert_eq!(
        follow_va::FN_TARGET_GETTER,
        0x6f34_3250,
        "target 门 FUN_6f343250([+0x254])"
    );
    assert_eq!(
        follow_va::FN_HANDLE_RESOLVE,
        0x6f03_7350,
        "句柄体 FUN_6f037350"
    );
    assert_eq!(
        follow_va::FN_POS_READ,
        0x6f66_6d50,
        "位置读 FUN_6f666d50（E-0254 事实D）"
    );
    assert_eq!(follow_va::FN_CAM_GETTER, 0x6f34_da20, "getter FUN_6f34da20");
    assert_eq!(follow_va::FN_CAM_COMMIT, 0x6f34_6440, "提交 FUN_6f346440");
    assert_eq!(
        follow_va::FN_PAN_INSTANT,
        0x6f34_4420,
        "PanCameraTo 瞬移 FUN_6f344420"
    );
    assert_eq!(
        follow_va::FN_CAM_GETTER,
        war3::camstate::cam_mgr::FN_MGR_GETTER,
        "相机 getter＝cam_mgr 带同址 join"
    );
    assert_eq!(
        follow_va::FN_CAM_COMMIT,
        war3::camstate::cam_mgr::FN_POSITION,
        "相机提交＝cam_mgr 带同址 join"
    );
    assert_eq!(
        follow_va::FN_PAN_INSTANT,
        war3::camstate::cam_mgr::FN_PAN_INSTANT,
        "PanCameraTo 产品面＝cam_mgr 带同址 join"
    );
}

/// 钉值 VA 全部映射在 shipped Game.dll 节表内（身份锚：地址在档＝映射在档；
/// 字节级转录归取证面，本套件不做）。
#[test]
fn pinned_vas_mapped_in_game_dll() {
    let Some(pe) = load_game_dll() else {
        return;
    };
    let pins = [
        ("FN_FOLLOW_BODY", follow_va::FN_FOLLOW_BODY),
        ("FN_PAN_CORE", follow_va::FN_PAN_CORE),
        ("FN_TARGET_GETTER", follow_va::FN_TARGET_GETTER),
        ("FN_HANDLE_RESOLVE", follow_va::FN_HANDLE_RESOLVE),
        ("FN_POS_READ", follow_va::FN_POS_READ),
        ("FN_CAM_GETTER", follow_va::FN_CAM_GETTER),
        ("FN_CAM_COMMIT", follow_va::FN_CAM_COMMIT),
        ("FN_PAN_INSTANT", follow_va::FN_PAN_INSTANT),
    ];
    for (name, va) in pins {
        assert!(
            pe.va_to_rva(va).is_some(),
            "CAMFOLLOW 钉 {name}={va:#x} 在 Game.dll 节表映射在档"
        );
    }
}

// ===== 行为向量：Motion 支（精确 f32） =====

#[test]
fn follow_motion_exact_vector() {
    let mut cam = cam100();
    let apply = follow_pan_on_hit(true, &full_gate(), Some((3100.0, 200.0)), &mut cam);
    println!(
        "CAMFOLLOW motion fired={} pan={:?} motion={:?}",
        apply.fired,
        apply.pan,
        cam.pan_motion()
    );
    assert!(apply.fired, "五门全过＋命中＝触发（e0340:564 门链全过形）");
    assert_eq!(
        apply.pan,
        Some(PanOutcome::Motion {
            duration_ms_per_s: 1.0,
            with_z: false,
        }),
        "dist=3000.0→duration=3000/3000=1.0（FUN_6f344420 速度基 3000 u/s）"
    );
    let m: PanMotion = cam.pan_motion().expect("Motion 支挂 +0x464 形");
    assert_eq!(
        m.velocity,
        [3000.0, 0.0],
        "velocity=dx·(1/duration)=[3000,0]"
    );
    assert_eq!(m.target, [3100.0, 200.0]);
    assert_eq!(m.elapsed, 0.0);
    assert_eq!(m.duration, 1.0);
}

// ===== 行为向量：Settled 支（dist<0.001 即时落位 vec z=0） =====

#[test]
fn follow_settled_zero_dist() {
    let mut cam = cam100();
    let apply = follow_pan_on_hit(true, &full_gate(), Some((100.0, 200.0)), &mut cam);
    println!(
        "CAMFOLLOW settled fired={} pan={:?} pos={:?}",
        apply.fired, apply.pan, cam.position
    );
    assert!(apply.fired);
    assert_eq!(
        apply.pan,
        Some(PanOutcome::Settled),
        "dist=0<0.001 即时落位"
    );
    assert_eq!(cam.position, [100.0, 200.0, 0.0], "raw 落位 vec z=0 形");
    assert!(cam.pan_motion().is_none(), "Settled 支零挂运动");
}

// ===== 门链逐门翻转＝零触发零写入（e0340:564 五门逐门负形） =====

#[test]
fn gate_flip_matrix_blocks() {
    let base = full_gate();
    let flips: [(&str, CameraFollowGateReadings); 5] = [
        (
            "camera_present",
            CameraFollowGateReadings {
                camera_present: false,
                ..base
            },
        ),
        (
            "handle_resolved",
            CameraFollowGateReadings {
                handle_resolved: false,
                ..base
            },
        ),
        (
            "is_live_agile",
            CameraFollowGateReadings {
                is_live_agile: false,
                ..base
            },
        ),
        (
            "obj_active",
            CameraFollowGateReadings {
                obj_active: false,
                ..base
            },
        ),
        (
            "vt100_nonzero",
            CameraFollowGateReadings {
                vt100_nonzero: false,
                ..base
            },
        ),
    ];
    for (name, gate) in flips {
        assert!(
            !camera_follow_gate(&gate),
            "{name} 翻转＝game_input 单源门败"
        );
        let mut cam = cam100();
        let before = cam.clone();
        let apply = follow_pan_on_hit(true, &gate, Some((3100.0, 200.0)), &mut cam);
        println!(
            "CAMFOLLOW flip {name} fired={} pan={:?}",
            apply.fired, apply.pan
        );
        assert_eq!(
            apply,
            CameraFollowApply {
                fired: false,
                pan: None
            },
            "{name} 门翻转＝不触发零施加"
        );
        assert_eq!(cam, before, "{name} 门翻转＝相机零写入");
    }
}

// ===== hit 败／位置缺席＝不触发零写入（R583 消费面契约负形） =====

#[test]
fn miss_and_absent_position_block() {
    let mut cam = cam100();
    let before = cam.clone();
    let apply = follow_pan_on_hit(false, &full_gate(), Some((3100.0, 200.0)), &mut cam);
    assert_eq!(
        apply,
        CameraFollowApply {
            fired: false,
            pan: None
        },
        "hit=false＝不触发"
    );
    assert_eq!(cam, before);

    let mut cam2 = cam100();
    let before2 = cam2.clone();
    let apply2 = follow_pan_on_hit(true, &full_gate(), None, &mut cam2);
    assert_eq!(
        apply2,
        CameraFollowApply {
            fired: false,
            pan: None
        },
        "unit_pos=None＝主单位门败形如实 false"
    );
    assert_eq!(cam2, before2);
}

// ===== 单源身份 join：32 门组合穷举＝driver 门行为≡game_input 单源 =====

#[test]
fn gate_combinations_exhaustive_identity() {
    for bits in 0..32u32 {
        let gate = CameraFollowGateReadings {
            camera_present: bits & 1 != 0,
            handle_resolved: bits & 2 != 0,
            is_live_agile: bits & 4 != 0,
            obj_active: bits & 8 != 0,
            vt100_nonzero: bits & 16 != 0,
        };
        let mut cam = cam100();
        let apply = follow_pan_on_hit(true, &gate, Some((3100.0, 200.0)), &mut cam);
        let manual_fired =
            camera_follow_on_hit(true, &gate, Some((3100.0, 200.0)), &mut |_, _| true);
        let expect = camera_follow_gate(&gate);
        assert_eq!(
            apply.fired, manual_fired,
            "bits={bits}：driver≡camera_follow_on_hit 手绑恒等"
        );
        assert_eq!(
            apply.fired, expect,
            "bits={bits}：driver 门行为≡camera_follow_gate 单源（零复制）"
        );
        assert_eq!(apply.pan.is_some(), expect, "bits={bits}：施加与触发同步");
    }
}

// ===== 单源身份 join：终态恒等（driver vs 手工组合 pan_instant） =====

#[test]
fn end_state_identity_against_manual_composition() {
    let gate = full_gate();
    let mut via_driver = cam100();
    let apply = follow_pan_on_hit(true, &gate, Some((3100.0, 200.0)), &mut via_driver);
    let mut manual = cam100();
    let mut manual_pan = None;
    let manual_fired = camera_follow_on_hit(true, &gate, Some((3100.0, 200.0)), &mut |x, y| {
        manual_pan = Some(manual.pan_instant(x, y, 0.0, false));
        true
    });
    assert_eq!(apply.fired, manual_fired);
    assert_eq!(apply.pan, manual_pan);
    assert_eq!(
        via_driver, manual,
        "driver 与手工组合＝同源行为恒等（零复制直连）"
    );
}
