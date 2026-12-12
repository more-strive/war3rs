//! 相机补间推进体公开契约套件（CAM-TWEEN 2026-12-12；CAM-EV ⑴⑹ 消费移交面；
//! 零 REA job）。
//!
//! 权威面＝`docs/evidence/e0323.md` 增补 CAM-EV：⑴ 真字节 V1–V5（rate=Δ/dur
//! 真字节除法、dur 原值透传无 abs 无钳、负时长 ⇒ rate 反号=**反向步进语义
//! 非立即结束**、角字段 [-π,π] 最短弧）；⑹ 推进体 FUN_6f11f280（entry+0x40
//! 软加 delta 逐帧）＋终止面（复位体+提交体对）。产品承载=`CameraState::
//! step_tweens`（显式 dt 输入；delta 精确帧位=沿留㊀；钳位施加层差异=沿留；
//! FLT_MAX 哨兵在本门不可达=沿留）。
//!
//! 钉值纪律：数值期望按 ⑴ 真字节语义独立复算（rate=Δ/dur 直除），不读
//! GPU/不抄产品输出。

use war3::world_runtime::camera_fog::camera::{clamp_camera_field, shortest_arc_diff, CameraState};

/// 正时长步进到到达（V1 同构正向）：distance 1650→5000 dur=2.0 ⇒ rate=1675；
/// 步 1.0s 走半程、再 1.0s 到达（f32 精确整值）并清补间；GetCameraField=
/// 推进后 fields（惰性直读同源）。
#[test]
fn positive_duration_steps_to_completion() {
    let mut cam = CameraState::new();
    let from = cam.get_field(0); // 1650.0
    cam.set_field(0, 5000.0, 2.0, false);
    assert_eq!(cam.active_tweens.len(), 1);
    assert_eq!(cam.active_tweens[0].elapsed, 0.0);
    cam.step_tweens(1.0);
    assert_eq!(cam.active_tweens.len(), 1, "未到时不清");
    assert_eq!(cam.active_tweens[0].elapsed, 1.0);
    assert_eq!(cam.get_field(0).to_bits(), (from + 1675.0).to_bits());
    cam.step_tweens(1.0);
    assert!(cam.active_tweens.is_empty(), "elapsed>=|dur| 到达清补间");
    assert_eq!(cam.get_field(0).to_bits(), 5000.0f32.to_bits());
    // 到达后再步进=零扰动（幂等）。
    cam.step_tweens(1.0);
    assert_eq!(cam.get_field(0).to_bits(), 5000.0f32.to_bits());
}

/// 负时长反向步进（CAM-EV ⑴ V1 定谳：`(5000−1650)/(−1.0)=−3350.0`、
/// dur=−1.0 原值透传）——fields 向**远离目标**方向走，dur 未到不清：
#[test]
fn negative_duration_reverse_steps_v1_semantics() {
    let mut cam = CameraState::new();
    cam.set_field(0, 5000.0, -1.0, false);
    // ⑴ rate=Δ/dur 真字节除法（负时长反号）。
    assert_eq!(cam.active_tweens.len(), 1);
    assert_eq!(cam.active_tweens[0].duration, -1.0);
    assert_eq!(cam.active_tweens[0].rate, -3350.0);
    // 步 0.5s：1650−1675=−25 → 钳 [100,10000]=100（钳位施加层=沿留声明）。
    cam.step_tweens(0.5);
    assert_eq!(cam.get_field(0), 100.0, "反向步进+钳位");
    assert_eq!(cam.active_tweens.len(), 1, "dur=−1 未到（elapsed=0.5）");
    // 步满 1.0s：到达清补间；fields=当前累计钳后值（快照层=沿留声明）。
    cam.step_tweens(0.5);
    assert!(cam.active_tweens.is_empty());
    let v = cam.get_field(0);
    assert_eq!(v, clamp_camera_field(0, v), "fields 恒在钳域");
}

/// 角字段负时长最短弧（CAM-EV ⑴ V2 语义：304°→10° Δ=+66°、rate=Δ/(−2)<0）：
#[test]
fn angle_field_shortest_arc_reverse_steps_v2_semantics() {
    let mut cam = CameraState::new(); // fields[2]=wrap(304°)
    let cur = cam.get_field(2);
    cam.set_field(2, 10.0, -2.0, true);
    let tw = cam.active_tweens[0];
    assert_eq!(tw.duration, -2.0);
    // ⑴ V2：直差经 6f3426a0 包差→[-π,π] 最短弧再除 dur（304°→10°=+66°）。
    let expect_rate = shortest_arc_diff(cur, 10.0f32.to_radians()) / -2.0;
    assert!(
        (tw.rate - expect_rate).abs() < 1e-6 && tw.rate < 0.0,
        "rate=最短弧/dur（V2 反号）: {}",
        tw.rate
    );
    let before = cam.get_field(2);
    cam.step_tweens(1.0);
    let after = cam.get_field(2);
    let delta = after - before;
    assert!(
        (delta - tw.rate).abs() < 1e-6,
        "1s 推进量=rate（弧度域反号）: {delta}"
    );
    assert!((0.0..=std::f32::consts::TAU).contains(&after), "写侧回卷");
}

/// 立即门（A4.1）与活跃补间：产品承载＝**canceled_fields 记录面**（既有
/// battle_camera_fog_e0323 套件锁），不移除旧 tween——原版「立即写入并
/// 取消补间」的终止时序精确帧位=沿留㊀。本测锁：立即值落 fields＋取消
/// 记录在案＋旧 tween 仍在（后续步进按 rate 继续推进=现状语义如实）。
#[test]
fn immediate_write_records_cancel_keeps_tween() {
    let mut cam = CameraState::new();
    cam.set_field(0, 5000.0, 2.0, false);
    assert_eq!(cam.active_tweens.len(), 1);
    cam.set_field(0, 2000.0, 0.0, false);
    assert_eq!(cam.get_field(0), 2000.0, "立即值落 fields");
    assert!(cam.canceled_fields.contains(&0), "取消记录面（A4.1）");
    assert_eq!(cam.active_tweens.len(), 1, "旧 tween 仍在（承载声明）");
    let before = cam.get_field(0);
    cam.step_tweens(1.0);
    let after = cam.get_field(0);
    assert_eq!(
        after.to_bits(),
        clamp_camera_field(0, before + cam.active_tweens[0].rate).to_bits(),
        "旧 tween 按 rate 继续推进（现状语义）"
    );
}

/// 链级供给面：camera_step_dt 车道缺席=false；在场=true 且推进同源。
#[test]
fn chain_step_dt_read_face() {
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
    assert!(!chain.camera_step_dt(0.025), "车道缺席=false");
    chain
        .install_script_lane(Vec::new(), Vec::new())
        .expect("空车道装载");
    assert!(chain.camera_step_dt(0.025), "车道在场=true");
    let cam = chain.camera_state().expect("读面在场");
    assert!(cam.active_tweens.is_empty(), "缺省态零补间");
}
