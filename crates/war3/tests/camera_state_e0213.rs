//! P2 摄像机刀验收（2026-11-16）：GameCamera 运行态状态机+输入施加+
//! 渲染键轨动画。
//!
//! 证据锚（零新 REA job，全部在库）：E-0213 面一/面③
//! （`evidence/summaries/e0213-camera.txt` ⑤⑧ 段函数体——FUN_6f344420/
//! 6f344750 平移双体、FUN_6f345760 域施加、FUN_6f341350 默认表、
//! FUN_6f346210 quickpos 环、FUN_6f345420 边界折叠、FUN_6f344ca0 复位）
//! + E-0235 刀5（CAMS 键轨）+ E-0189（相机契约=模型 Camera 节点域）。
//! Pending 面（pan tick 目标映射 FUN_6f666d50/边缘滚动读点/边界钳制施加/
//! 视图矩阵组装/域业务名）不在本套断言——结构化注记见 camstate 模块档头。

use war3::camstate::{
    CameraRenderFace, DefaultTableIndexError, FieldOutcome, GameCamera, PanOutcome, RotateShape,
    CAMERA_FIELD_ANGLE_UNITS, PAN_TWEEN_SECS,
};
use war3::game_input::{InputCommandBus, InputEvent, PanReadings};

mod common;

fn approx(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

fn readings(open: bool) -> PanReadings {
    PanReadings {
        pan_enabled: open,
        occupied_user: false,
        quickpos_ring_empty: true,
        obj84_getter_zero: true,
    }
}

// ===== 默认镜头表（FUN_6f341350 选档与逐域施加） =====

/// gear=0/sub=0：field 0/2 共源 304 档、field 5=90°（idx2<0x12 取 AoA 位）、
/// field 1=5000.0（FOV 位形）、field 3=0x3f9c61ab、域 9 度旗 1 转换。
#[test]
fn default_table_gear0() {
    let mut cam = GameCamera::new([0.0; 3], 0, 0, None);
    cam.fields[7] = 777.0; // 域 7 不施加（raw 无 7 调用）——保持旧值
    cam.apply_default_table(0.0, [10.0, 20.0]).unwrap();
    assert!(approx(cam.fields[0], 304.0), "field0=gear0 档");
    assert!(approx(cam.fields[1], 5000.0), "field1=FOV 位形值");
    assert!(approx(cam.fields[2], 304.0_f32.to_radians()));
    assert!(approx(cam.fields[3], f32::from_bits(0x3f9c_61ab)));
    assert_eq!(cam.fields[4], 0.0);
    assert!(
        approx(cam.fields[5], 90.0_f32.to_radians()),
        "idx2=0<0x12→90°"
    );
    assert_eq!(cam.fields[6], 0.0);
    assert_eq!(cam.fields[7], 777.0, "域 7 不施加（raw 施加序无 7）");
    assert_eq!(cam.fields[8], 10.0, "f89 显式供给（FUN_6f02a2f0 未取）");
    assert!(approx(cam.fields[9], 20.0_f32.to_radians()), "域 9 度旗 1");
}

/// gear 档位族：0..5 直选 {304,311,318,325,332,335}，≥6 归 0 档；
/// sub×6 副选档把 idx2 推入 0x12..0x17 时 field 5 取 {1650..1400,332,335}。
#[test]
fn default_table_gear_families() {
    let mut cam = GameCamera::new([0.0; 3], 5, 0, None);
    cam.apply_default_table(0.0, [0.0; 2]).unwrap();
    assert!(approx(cam.fields[0], 335.0), "gear=5→第五档");
    let mut cam = GameCamera::new([0.0; 3], 6, 0, None);
    cam.apply_default_table(0.0, [0.0; 2]).unwrap();
    assert!(approx(cam.fields[0], 304.0), "gear≥6→归 0 档");
    let mut cam = GameCamera::new([0.0; 3], 12, 1, None);
    cam.apply_default_table(0.0, [0.0; 2]).unwrap();
    assert!(approx(cam.fields[0], 304.0), "gear=12≥6→field 0 归 0 档");
    // CAM-W（R225）勘正钉：field 5 施加经 FUN_6f345760 case5→FUN_6f045720 写面
    // 严格回卷 [0,2π)（E-0323 A3.4 真字节＋e0213-camera.txt 1412 行 degrees 旗=1
    // 全表）——1650°≡210°（mod 360°）。旧钉 1650°→rad 未回卷系 A3.4 入库前
    // 旧模型（2026-11-16 建套），按证据超期更正。
    assert!(
        approx(cam.fields[5], 210.0_f32.to_radians()),
        "idx2=12+1×6=18=0x12→1650 档角度化＋A3.4 写面回卷≡210°"
    );
    // idx2 ≥0x18：raw 为栈越界读——模型结构化拒绝。
    let mut cam = GameCamera::new([0.0; 3], 18, 1, None);
    assert_eq!(
        cam.apply_default_table(0.0, [0.0; 2]),
        Err(DefaultTableIndexError(24))
    );
}

// ===== 平移双体（FUN_6f344420 / FUN_6f344750） =====

/// 瞬移=3000 单位/s 常速（duration=dist/3000）；dist<0.001 即时落位
/// （vec z=0）；with_z 建 z motion。
#[test]
fn pan_instant_speed_and_settle() {
    let mut cam = GameCamera::new([0.0, 0.0, 100.0], 0, 0, None);
    // dist=3000 → duration=1.0s（3000 单位/s 钉值）。
    let out = cam.pan_instant(3000.0, 0.0, 0.0, false);
    assert!(
        matches!(out, PanOutcome::Motion { duration_ms_per_s: d, with_z: false } if approx(d, 1.0))
    );
    cam.advance(0.5);
    assert!(approx(cam.position[0], 1500.0), "半程=常速直推");
    cam.advance(0.5);
    assert!(approx(cam.position[0], 3000.0), "封顶落终点");
    assert_eq!(cam.pan_motion(), None, "到达清运动");
    // 重复 advance 幂等。
    cam.advance(0.1);
    assert!(approx(cam.position[0], 3000.0));
    // dist<0.001 → Settled 且 z 写 0（raw 即时落位 vec={x,y,0}）。
    cam.position = [0.0, 0.0, 100.0];
    let out = cam.pan_instant(0.0005, 0.0, 0.0, false);
    assert_eq!(out, PanOutcome::Settled);
    assert!((cam.position[2]).abs() < 1e-6, "即时落位 z=0");
    // with_z：同 duration 的 z motion 到绝对目标。
    let mut cam = GameCamera::new([0.0, 0.0, 0.0], 0, 0, None);
    cam.pan_instant(3000.0, 0.0, 500.0, true);
    assert!(cam.z_tween_flag, "+0x1cc=1");
    cam.advance(0.5);
    assert!(approx(cam.position[2], 250.0), "z 中点=线性半程");
    cam.advance(0.5);
    assert!(approx(cam.position[2], 500.0));
}

/// timed：duration<0.001 即落位；dist<0.001 即落位（z 支不施加——raw
/// 提前 return）；否则 0.5s tween 中点=半程。
#[test]
fn pan_timed_gates_and_midpoint() {
    let mut cam = GameCamera::new([0.0; 3], 0, 0, None);
    assert_eq!(
        cam.pan_timed(100.0, 0.0, 0.0005, 0.0, false),
        PanOutcome::Settled,
        "duration<0.001 即时落位"
    );
    assert_eq!(cam.position[0], 100.0);
    cam.position = [50.0, 0.0, 7.0];
    assert_eq!(
        cam.pan_timed(50.0, 0.0, 1.0, 9.0, true),
        PanOutcome::Settled,
        "dist<0.001 即时落位"
    );
    assert_eq!(
        (cam.position[0], cam.position[2]),
        (50.0, 0.0),
        "落位 z=0、z 支不施加"
    );
    assert_eq!(cam.z_motion(), None);
    // 0.5s tween（FUN_6f27d450 尾段常量=PAN_TWEEN_SECS 单一源）。
    assert_eq!(PAN_TWEEN_SECS, 0.5);
    let mut cam = GameCamera::new([0.0; 3], 0, 0, None);
    let out = cam.pan_timed(100.0, 0.0, PAN_TWEEN_SECS, 0.0, false);
    assert!(matches!(out, PanOutcome::Motion { .. }));
    cam.advance(PAN_TWEEN_SECS / 2.0);
    assert!(approx(cam.position[0], 50.0), "线性中点");
}

// ===== 域施加（FUN_6f345760） =====

/// immediate 全域真值表：plain {0,1,6,7,8} 忽略度旗；角度域 {2,3,4,5,9}
/// 度旗 ×π/180（勘正表单一源）；越界=no-op。
#[test]
fn set_field_immediate_truth_table() {
    assert_eq!(CAMERA_FIELD_ANGLE_UNITS, [2, 3, 4, 5, 9], "勘正候选钉死");
    let mut cam = GameCamera::new([0.0; 3], 0, 0, None);
    cam.set_field(0, 1650.0, 0.0, true);
    assert_eq!(cam.fields[0], 1650.0, "plain 域忽略度旗");
    cam.set_field(2, 90.0, 0.0, true);
    assert!(approx(cam.fields[2], std::f32::consts::FRAC_PI_2));
    cam.set_field(3, 1.5, 0.0, false);
    assert_eq!(cam.fields[3], 1.5);
    cam.set_field(9, 180.0, 0.0, true);
    assert!(approx(cam.fields[9], std::f32::consts::PI));
    assert_eq!(cam.set_field(10, 5.0, 0.0, false), FieldOutcome::NoOp);
}

/// timed：plain 线性推进；角度域 {2,3,4,5} 最短弧差（350°→10° 走 +20°）、
/// 域 9 直接差（350°→10° 走 −340°）；immediate 施加先清 tween。
#[test]
fn set_field_timed_wrap_families() {
    let mut cam = GameCamera::new([0.0; 3], 0, 0, None);
    assert_eq!(cam.set_field(0, 100.0, 1.0, false), FieldOutcome::Tween);
    cam.advance(0.5);
    assert!(approx(cam.fields[0], 50.0));
    cam.advance(0.5);
    assert!(approx(cam.fields[0], 100.0));
    assert_eq!(cam.field_tween(0), None, "到达清 tween");
    // wrap 族：350° 起 → 10° 目标（度旗路径）。
    let mut cam = GameCamera::new([0.0; 3], 0, 0, None);
    cam.set_field(2, 350.0, 0.0, true);
    cam.set_field(2, 10.0, 1.0, true);
    cam.advance(0.5);
    assert!(
        approx(cam.fields[2], 360.0_f32.to_radians()),
        "最短弧=+20°方向（FUN_6f11fe70 形状承载）"
    );
    // 域 9 直接差：同起终点走 −340°。
    let mut cam = GameCamera::new([0.0; 3], 0, 0, None);
    cam.set_field(9, 350.0, 0.0, true);
    cam.set_field(9, 10.0, 1.0, true);
    cam.advance(0.5);
    assert!(
        approx(cam.fields[9], 180.0_f32.to_radians()),
        "域 9 无 wrap"
    );
    // immediate 清 tween（FUN_6f346ae0）。
    let mut cam = GameCamera::new([0.0; 3], 0, 0, None);
    cam.set_field(0, 100.0, 1.0, false);
    cam.set_field(0, 42.0, 0.0, false);
    assert_eq!(cam.field_tween(0), None);
    assert_eq!(cam.fields[0], 42.0);
}

// ===== quickpos 环 / 边界折叠 / 位置直写 / 复位 =====

/// 容量 4 推 6：头=6%4=2、计数封顶 4、元素按头位覆盖、+0x9c 清 0。
#[test]
fn quickpos_ring_wraparound() {
    let mut cam = GameCamera::new([0.0; 3], 0, 0, None);
    assert!(cam.push_quickpos(1.0, 1.0).is_err(), "容量未初始化拒绝");
    let mut cam = GameCamera::new([0.0; 3], 0, 0, Some(4));
    for i in 1..=6 {
        cam.push_quickpos(i as f32, 0.0).unwrap();
    }
    let ring = cam.quickpos().unwrap();
    assert_eq!((ring.head, ring.count), (2, 4));
    assert_eq!(ring.entries[2], [6.0, 0.0, 0.0], "最新写入头位");
    assert_eq!(ring.entries[1], [5.0, 0.0, 0.0]);
    assert!(!ring.flag_9c, "+0x9c=0");
}

/// 折叠乱序角点（FUN_6f345420 min/max 四值+原序存储；四角变换未证→
/// 已变换角点注入契约）。
#[test]
fn bounds_fold_disorder() {
    let mut cam = GameCamera::new([0.0; 3], 0, 0, None);
    cam.set_bounds([[100.0, 50.0], [0.0, 0.0], [50.0, 100.0], [0.0, 50.0]]);
    let b = cam.bounds.unwrap();
    assert_eq!(
        (b.min_x, b.min_y, b.max_x, b.max_y),
        (0.0, 0.0, 100.0, 100.0)
    );
    assert_eq!(b.corners[2], [50.0, 100.0], "角点原序存储");
}

/// 位置直写：位移超阈值→监听器脏旗 true（`[CGameUI+0x3bc]+0x38c=1`）。
#[test]
fn set_position_dirty_flag() {
    let mut cam = GameCamera::new([0.0; 3], 0, 0, None);
    assert!(!cam.set_position(5.0, 0.0, 10.0), "位移 5<10 不置旗");
    assert!(cam.set_position(25.0, 0.0, 10.0), "位移 20>10 置旗");
    assert_eq!(cam.position, [25.0, 0.0, 0.0]);
}

/// 复位（FUN_6f344ca0）：清 gear/sub/tween/运动→默认表重施加（gear=0）；
/// position 不动。
#[test]
fn reset_clears_and_reapplies_default() {
    let mut cam = GameCamera::new([9.0, 9.0, 9.0], 5, 1, None);
    cam.pan_timed(1000.0, 0.0, 2.0, 0.0, true);
    cam.set_field(0, 100.0, 5.0, false);
    cam.target_controller = Some(3);
    cam.reset(0.0, [1.0, 2.0]).unwrap();
    assert_eq!((cam.gear, cam.sub_gear), (0, 0));
    assert_eq!(cam.pan_motion(), None);
    assert_eq!(cam.z_motion(), None);
    assert!(!cam.z_tween_flag);
    assert_eq!(cam.target_controller, None);
    assert_eq!(cam.field_tween(0), None);
    assert!(approx(cam.fields[0], 304.0), "gear 清零→0 档重施加");
    assert_eq!(
        cam.position,
        [9.0, 9.0, 9.0],
        "reset 不动位置（读回写回净零）"
    );
}

// ===== 旋转形状 / 渲染通道 =====

/// 旋转模式差向量（raw 符号向 cur−input）与 tween 门（DAT_6fbb81d4 读数
/// 显式供给）。
#[test]
fn rotate_shape_and_gate() {
    let s =
        war3::camstate::rotate_mode_shape([10.0, 20.0, 30.0], [13.0, 24.0, 36.0], [1.0, 2.0, 3.0]);
    assert_eq!(
        s,
        RotateShape {
            target_point: [10.0, 20.0, 30.0],
            delta_a: [3.0, 4.0, 6.0],
            delta_b: [-9.0, -18.0, -27.0],
        }
    );
    assert!(war3::camstate::rotate_tween_takes_motion(1.0, 0.5));
    assert!(!war3::camstate::rotate_tween_takes_motion(0.5, 0.5));
}

/// 渲染通道投影（CameraRenderFace）：位置/域值/档位/运动在场位——视图
/// 矩阵组装未证，通道只携带已证域。
#[test]
fn render_face_projection() {
    let mut cam = GameCamera::new([1.0, 2.0, 3.0], 3, 2, None);
    cam.set_bounds([[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]]);
    cam.pan_timed(900.0, 0.0, 1.0, 0.0, false);
    let face: CameraRenderFace = cam.render_face();
    assert_eq!(face.position, [1.0, 2.0, 3.0]);
    assert_eq!((face.gear, face.sub_gear), (3, 2));
    assert!(face.pan_active);
    assert_eq!(face.bounds.map(|b| (b.max_x, b.max_y)), Some((10.0, 10.0)));
}

// ===== 输入施加端到端（funnel：CameraPanTick → 总线 → GameCamera） =====

mod funnel {
    use super::*;
    use war3::game_input::SourcedInput;
    use war3::game_session::{self, LoadPolicy};
    use war3::netcmd::SendGateReadings;

    const CORPUS: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/WarcraftIIIFrozenThrone"
    );

    fn booty_session(tag: &str) -> Option<game_session::GameSession> {
        let src = std::path::Path::new(CORPUS).join("war3.mpq");
        if !src.exists() {
            eprintln!("skip-with-reason: corpus missing: {}", src.display());
            return None;
        }
        let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
        let crypt = war3::mpq::CryptTable::new();
        let blob = archive
            .read_file(&crypt, b"(2)BootyBay.w3m")
            .expect("BootyBay 提取失败");
        let tmp = std::env::temp_dir().join(format!("camera_state_booty_{tag}.w3m"));
        std::fs::write(&tmp, &blob).expect("临时容器写盘");
        match game_session::LoadSession::new(&tmp, LoadPolicy::default()).run() {
            game_session::StartOutcome::Started(s) => Some(s),
            other => panic!("BootyBay 会话启动失败：{other:?}"),
        }
    }

    /// 固定输入序列：WaitWorld（is_in_game）开门→PanCommand 入暂存→
    /// apply_pans_to_camera（0.5s tween）→advance 逐帧→位置轨迹钉值。
    #[test]
    fn pan_tick_sequence_applies_to_camera() {
        let Some(mut session) = booty_session("seq") else {
            return;
        };
        let mut bus = InputCommandBus::new();
        let mut cam = GameCamera::new([0.0, 0.0, 0.0], 0, 0, None);
        // 序列：3 条 pan tick（300/0 两条重复施加改目标；700/0 目标缓存读数
        // 直通——R335 定谳无载荷钳，钳语义在累加器 DAT_6fbe4fc4 min 0.5f）。
        for (x, y) in [(300.0, 0.0), (300.0, 0.0), (700.0, 0.0)] {
            bus.feed(
                &mut session,
                SourcedInput::host(InputEvent::CameraPanTick {
                    x,
                    y,
                    readings: readings(true),
                }),
                &SendGateReadings::OPEN,
            );
        }
        let applies = bus.apply_pans_to_camera(&mut cam);
        assert_eq!(applies.len(), 3, "三条全部入队（门全开）");
        assert!(applies.iter().all(|a| a.applied), "Tween 支全部施加");
        let PanOutcome::Motion {
            duration_ms_per_s: d,
            ..
        } = applies[2].outcome
        else {
            panic!("末条应建 motion");
        };
        assert!(approx(d, 0.5), "0.5s tween=PAN_TWEEN_SECS 单一源");
        cam.advance(0.25);
        assert!(approx(cam.position[0], 350.0), "1/4 周期=半程（700 目标）");
        cam.advance(0.25);
        assert!(approx(cam.position[0], 700.0), "到达目标缓存读数目标");
    }

    /// 冻结支：使能门断→PanFrozenNoted→暂存队列空→施加面空转。
    #[test]
    fn pan_tick_frozen_not_applied() {
        let Some(mut session) = booty_session("frozen") else {
            return;
        };
        let mut bus = InputCommandBus::new();
        let mut cam = GameCamera::new([5.0, 5.0, 0.0], 0, 0, None);
        let rec = bus.feed(
            &mut session,
            SourcedInput::host(InputEvent::CameraPanTick {
                x: 300.0,
                y: 0.0,
                readings: readings(false), // DAT_6fbe4fd0==0
            }),
            &SendGateReadings::OPEN,
        );
        assert!(
            matches!(rec.outcome, war3::game_input::Outcome::PanFrozen(_)),
            "使能门断→冻结"
        );
        assert!(bus.apply_pans_to_camera(&mut cam).is_empty());
        assert_eq!(
            cam.position,
            [5.0, 5.0, 0.0],
            "冻结零位移（暂停冻结锚静态面）"
        );
    }
}

// ===== 渲染键轨动画（E-0235 刀5 消费——真档 Camera01 锚） =====

mod render_anim {
    use super::*;
    use std::path::Path;

    use common::sha256;
    use war3::model::parse;
    use war3::mpq::{crypt::CryptTable, Archive};
    use war3::render::model3d::SceneCamera;

    const INSTALL: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/WarcraftIIIFrozenThrone"
    );
    const MDLX_SHA256: &str = "cc2f5bc76ce3d0d456bf193338ed02ffdbebbf6271fbbefe630d7f954e89bf6a";

    fn hex(bytes: &[u8]) -> String {
        let mut s = String::with_capacity(bytes.len() * 2);
        for b in bytes {
            s.push_str(&format!("{b:02x}"));
        }
        s
    }

    fn menuscene() -> Option<Vec<u8>> {
        let path = Path::new(INSTALL).join("war3.mpq");
        if !path.exists() {
            eprintln!("skip-with-reason: corpus missing: {}", path.display());
            return None;
        }
        let crypt = CryptTable::new();
        let mut arch = match Archive::open(&path) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("skip-with-reason: war3.mpq open failed: {e}");
                return None;
            }
        };
        match arch.read_file(&crypt, b"UI\\Glues\\MainMenu\\MainMenu3d\\MainMenu3d.mdx") {
            Ok(d) => {
                assert_eq!(hex(&sha256(&d)), MDLX_SHA256, "MainMenu3d.mdx 身份门");
                Some(d)
            }
            Err(e) => {
                eprintln!("skip-with-reason: MainMenu3d.mdx extract failed: {e}");
                None
            }
        }
    }

    /// Camera01：t=0 采样=静态位（KCTR f0=[0,0,0]）；t≥尾帧=静态位+尾帧
    /// 偏移（加法承载自洽）；roll=KCRL 首帧；KCVS 缺席=None。
    #[test]
    fn camera01_keytrack_sampling() {
        let Some(data) = menuscene() else {
            return;
        };
        let model = parse(&data).expect("MainMenu3d.mdx 解析");
        let cam = model
            .cameras
            .first()
            .expect("MainMenu3d 有 Camera01（E-0235 刀5 锚）");
        let (s0, f0) = SceneCamera::animated_from(cam, 0.0);
        let static_s = SceneCamera::from_first(cam);
        assert_eq!(s0.eye, static_s.eye, "KCTR f0=[0,0,0]→t=0 即静态位");
        assert_eq!(f0.roll, cam.roll.as_ref().map(|k| k.frames[0].values[0]));
        assert_eq!(f0.visibility, None, "KCVS 语料零样本");
        assert!(f0.translation_sampled && f0.target_translation_sampled);
        // t≥尾帧：eye=静态位+KCTR 尾帧偏移（自洽断言=加法承载）。
        let kctr = cam.translation.as_ref().unwrap();
        let last_t = kctr.frames.last().unwrap().time as f32;
        let (send, _) = SceneCamera::animated_from(cam, last_t);
        let lv = &kctr.frames.last().unwrap().values;
        for i in 0..3 {
            assert!(
                approx(send.eye[i], static_s.eye[i] + lv[i]),
                "尾帧=静态位+偏移（i={i}）"
            );
        }
    }
}
