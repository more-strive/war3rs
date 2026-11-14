//! 输入事件 → 会话命令泵验收（持续循环班·刀1：暂停/恢复切换输入族）。
//!
//! 证据锚（全部在库，零新取证）：E-0094（线四键盘激活链 press→release→
//! click+激活门+键面归类）、E-0101（fire 起源链+鼠标路径反证——本刀零鼠标面）、
//! E-0210（子码 0x01/0x02 命令码域+泵 case 表+实时门）、E-0213（面②切换钮
//! 汇编定案+构造/发送对）、E-0167⑤/E-0192（MainPanel case0 PauseButton→
//! 切换钮，经 cases::ESC_MAIN_CASES 单一源）。
//!
//! 覆盖：按下/释放/重复/暂停态（方向翻转与配对序）/未知事件/激活门拦/
//! 离局拒绝/结构化记录与拒绝原因。

use std::path::{Path, PathBuf};

use war3::game_input::{
    Family, GameInputPump, InputEvent, InputReject, KeyKind, Outcome, ToggleDirection,
};
use war3::game_session::{self, CommandResult, LoadPolicy, SessionCommand};
use war3::glue::evtrt::{key_face, KeyFace};
use war3::glue::ingame::{Phase, PAUSE_EMIT, RESUME_EMIT};
use war3::mpq::{Archive, CryptTable};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// war3.mpq 档内 (2)BootyBay.w3m 提取到临时盘（与 game_session_e0212 同法；
/// `tag` 区分并行测试的临时文件名）。
fn booty_session(tag: &str) -> game_session::GameSession {
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp: PathBuf = std::env::temp_dir().join(format!("game_input_e0094_booty_{tag}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    match game_session::LoadSession::new(tmp, LoadPolicy::default()).run() {
        game_session::StartOutcome::Started(s) => s,
        other => panic!("Booty Bay 起会话失败：{other:?}"),
    }
}

fn key(vk: u32, kind: KeyKind) -> InputEvent {
    InputEvent::Key {
        vk,
        kind,
        gate: war3::game_input::ACTIVATE_GATE_OPEN,
    }
}

fn vk_return() -> u32 {
    0x0D
}

fn vk_space() -> u32 {
    war3::glue::evtrt::VK_SPACE
}

/// 路径①按下→释放完整激活：Enter 面首发 Pause（会话未暂停）。
#[test]
fn enter_press_then_release_emits_pause() {
    let mut session = booty_session("enter_pause");
    assert_eq!(session.phase(), Phase::WaitWorld);
    assert!(!session.lifecycle().paused());
    let mut pump = GameInputPump::new();

    // 按下：登记，无命令。
    let rec = pump.feed(&mut session, key(vk_return(), KeyKind::Press));
    assert_eq!(rec.family, Family::PauseToggle);
    assert_eq!(
        rec.outcome,
        Outcome::KeyDown {
            face: KeyFace::Return
        }
    );
    assert!(!session.lifecycle().paused());

    // 释放：激活链完成（press→release→click）→ 切换钮 → submit(Pause)。
    let rec = pump.feed(&mut session, key(vk_return(), KeyKind::Release));
    let Outcome::ToggleSubmitted {
        direction,
        echo,
        result,
    } = rec.outcome
    else {
        panic!("释放后应为 ToggleSubmitted：{}", rec.summary());
    };
    assert_eq!(direction, ToggleDirection::Pause);
    assert_eq!(result, CommandResult::Emitted(PAUSE_EMIT));
    assert_eq!(echo.subcode, 0x01);
    assert_eq!(echo.name, "Pause");
    assert_eq!(echo.code, 0x0a_0001);
    assert_eq!(echo.state_byte, 1);
    assert_eq!(echo.ctor_va, war3::camstate::pause_vtables::FN_CTOR_PAUSE);
    assert_eq!(
        echo.send_core_va,
        war3::camstate::pause_vtables::FN_SEND_PAUSE
    );
    assert_eq!(echo.key, war3::glue::ctrlrt::targets::CLICK_KEY_ACTIVATE);
    assert_eq!(echo.key_param, 0);
    // 会话旗已翻（submit→Lifecycle::pause）。
    assert!(session.lifecycle().paused());
    // 记录留痕：两条。
    assert_eq!(pump.records().len(), 2);
}

/// 路径②Space 面激活：键面=0x40060064/param 0x20（E-0108④）。
#[test]
fn space_face_activation_records_key_face() {
    let mut session = booty_session("space_pause");
    let mut pump = GameInputPump::new();
    assert_eq!(key_face(vk_space()), KeyFace::Space);
    pump.feed(&mut session, key(vk_space(), KeyKind::Press));
    let rec = pump.feed(&mut session, key(vk_space(), KeyKind::Release));
    let Outcome::ToggleSubmitted { echo, .. } = &rec.outcome else {
        panic!("Space 释放应激活：{}", rec.summary());
    };
    assert_eq!(echo.key, war3::glue::ctrlrt::targets::CLICK_KEY_SELF);
    assert_eq!(echo.key_param, war3::glue::ctrlrt::SPACE_PAYLOAD);
    assert!(session.lifecycle().paused());
}

/// 路径③重复键：按住期重复 KEYDOWN 不构成新激活（激活序要求 release
/// 完成才发 click）；无按下态的重复键=拒绝。
#[test]
fn repeat_does_not_reactivate_and_orphan_repeat_rejected() {
    let mut session = booty_session("repeat");
    let mut pump = GameInputPump::new();
    pump.feed(&mut session, key(vk_return(), KeyKind::Press));
    for _ in 0..3 {
        let rec = pump.feed(&mut session, key(vk_return(), KeyKind::Repeat));
        assert_eq!(
            rec.outcome,
            Outcome::KeyRepeat {
                face: KeyFace::Return
            }
        );
    }
    assert!(!session.lifecycle().paused(), "重复键不得发命令");
    let rec = pump.feed(&mut session, key(vk_return(), KeyKind::Release));
    assert!(matches!(rec.outcome, Outcome::ToggleSubmitted { .. }));

    // 无按下态重复键：结构化拒绝。
    let rec = pump.feed(&mut session, key(vk_return(), KeyKind::Repeat));
    assert_eq!(
        rec.outcome,
        Outcome::Rejected(InputReject::RepeatWithoutPress(KeyFace::Return))
    );
    // 全程恰一条命令记录。
    assert_eq!(
        pump.records()
            .iter()
            .filter(|r| matches!(r.outcome, Outcome::ToggleSubmitted { .. }))
            .count(),
        1
    );
}

/// 路径④释放无按下：press→release→click 链断裂=拒绝。
#[test]
fn release_without_press_rejected() {
    let mut session = booty_session("orphan_release");
    let mut pump = GameInputPump::new();
    let rec = pump.feed(&mut session, key(vk_return(), KeyKind::Release));
    assert_eq!(
        rec.outcome,
        Outcome::Rejected(InputReject::ReleaseWithoutPress(KeyFace::Return))
    );
    assert!(!session.lifecycle().paused());
}

/// 路径⑤激活门拦：flags 0x40（RETURN 不激活位）/type 非激活路——
/// 分发器落默认尾，激活链不启动。
#[test]
fn activation_gate_blocks() {
    let mut session = booty_session("gate_block");
    let mut pump = GameInputPump::new();
    for (flags, obj_type, reason) in [
        (0x40u32, 6u32, "flags 0x40（RETURN 不激活位）"),
        (0u32, 7, "type 非激活路（跳表字节非 0，落默认尾）"),
    ] {
        let gate = war3::glue::evtrt::ActivateGate { flags, obj_type };
        pump.feed(
            &mut session,
            InputEvent::Key {
                vk: vk_return(),
                kind: KeyKind::Press,
                gate,
            },
        );
        let rec = pump.feed(
            &mut session,
            InputEvent::Key {
                vk: vk_return(),
                kind: KeyKind::Release,
                gate,
            },
        );
        assert_eq!(
            rec.outcome,
            Outcome::Rejected(InputReject::ActivateBlocked {
                face: KeyFace::Return,
                reason
            })
        );
    }
    assert!(!session.lifecycle().paused());
}

/// 路径⑥暂停态：已暂停时再按切换钮 → Unpause 支（`+0x170` 非 0 支）；
/// 配对序 Pause→Unpause→Pause→Unpause 全 Emitted、零拒绝——泵派生命令
/// 恒配对（AlreadyPaused/NotPaused 违例在泵路径不可达=配对语义模型推论）。
#[test]
fn paused_state_flips_direction_and_pairs() {
    let mut session = booty_session("pairing");
    let mut pump = GameInputPump::new();
    let dirs = [
        ToggleDirection::Pause,
        ToggleDirection::Unpause,
        ToggleDirection::Pause,
        ToggleDirection::Unpause,
    ];
    let emits = [PAUSE_EMIT, RESUME_EMIT, PAUSE_EMIT, RESUME_EMIT];
    for (i, (want_dir, want_emit)) in dirs.iter().zip(emits.iter()).enumerate() {
        pump.feed(&mut session, key(vk_return(), KeyKind::Press));
        let rec = pump.feed(&mut session, key(vk_return(), KeyKind::Release));
        let Outcome::ToggleSubmitted {
            direction, result, ..
        } = &rec.outcome
        else {
            panic!("第 {} 次切换应提交：{}", i + 1, rec.summary());
        };
        assert_eq!(direction, want_dir, "第 {} 次方向", i + 1);
        assert_eq!(result, &CommandResult::Emitted(*want_emit));
    }
    assert!(!session.lifecycle().paused());
    assert!(
        pump.records()
            .iter()
            .all(|r| !matches!(r.outcome, Outcome::Rejected(_))),
        "配对序零拒绝"
    );
}

/// 路径⑦离局后切换：submit → Rejected(PauseNotInGame) ——结构化
/// SessionRejected 记录（E-0213 面② 命令对只在局内）。
#[test]
fn toggle_after_exit_rejected_by_session() {
    let mut session = booty_session("after_exit");
    assert!(matches!(
        session.submit(SessionCommand::ExitToMenu),
        CommandResult::Exited(_)
    ));
    let mut pump = GameInputPump::new();
    pump.feed(&mut session, key(vk_return(), KeyKind::Press));
    let rec = pump.feed(&mut session, key(vk_return(), KeyKind::Release));
    match &rec.outcome {
        Outcome::Rejected(InputReject::SessionRejected { direction, reason }) => {
            assert_eq!(direction, &ToggleDirection::Pause);
            assert!(reason.contains("对局相位"), "reason={reason}");
        }
        other => panic!("离局切换应被会话拒：{other:?}"),
    }
}

/// 路径⑧未知事件：未在库键面（KeyFace::Unrouted 不造）/TAB 焦点导航/
/// 未在库输入族——三种结构化拒绝。
#[test]
fn unknown_events_rejected() {
    let mut session = booty_session("unknown");
    let mut pump = GameInputPump::new();
    // 未在库键面（如 'A'）。
    let rec = pump.feed(&mut session, key(0x41, KeyKind::Press));
    assert_eq!(
        rec.outcome,
        Outcome::Rejected(InputReject::KeyFaceUnrouted(0x41))
    );
    assert_eq!(rec.family, Family::UnknownInput);
    // TAB=焦点导航域，无会话命令面。
    let rec = pump.feed(
        &mut session,
        InputEvent::Key {
            vk: 0x09,
            kind: KeyKind::Press,
            gate: war3::game_input::ACTIVATE_GATE_OPEN,
        },
    );
    assert!(matches!(
        rec.outcome,
        Outcome::Rejected(InputReject::NoSessionCommand { .. })
    ));
    // 未在库输入族。
    let rec = pump.feed(&mut session, InputEvent::Unknown("未在库输入族"));
    assert!(matches!(
        rec.outcome,
        Outcome::Rejected(InputReject::NoSessionCommand { .. })
    ));
    assert_eq!(rec.family, Family::UnknownInput);
}

/// 契约表与跨模块单一源对合：MainPanel case0=切换钮、命令码域
/// netcmd/camstate/ingame 三源同值、泵 case 表含 0x01/0x02、实时门。
#[test]
fn contract_and_cross_module_identity() {
    let row = &war3::game_input::INPUT_CONTRACT[0];
    assert_eq!(row.family, Family::PauseToggle);
    for e in ["E-0094", "E-0101", "E-0210", "E-0213"] {
        assert!(row.evidence.contains(&e), "缺 {e}");
    }
    // MainPanel case0 PauseButton → 切换钮（cases 单一源）。
    let case0 = war3::glue::cases::esc_main_case(0).expect("case0 在表");
    assert_eq!(
        case0.source,
        war3::glue::cases::CaseSource::Fdf("PauseButton")
    );
    assert_eq!(
        case0.handler_va,
        war3::camstate::pause_vtables::FN_UI_TOGGLE
    );
    // 命令码三源同值。
    assert_eq!(war3::netcmd::code(0x01), war3::camstate::CMD_PAUSE);
    assert_eq!(war3::netcmd::code(0x02), war3::camstate::CMD_UNPAUSE);
    assert_eq!(war3::netcmd::command_name(0x01), Some("Pause"));
    assert_eq!(war3::netcmd::command_name(0x02), Some("Unpause"));
    // 泵 case 表（E-0210 表2）。
    let arm1 = war3::netcmd::pump_arm(0x01).expect("泵 case 0x01");
    assert_eq!(arm1.class, "CNetCommandPause");
    let arm2 = war3::netcmd::pump_arm(0x02).expect("泵 case 0x02");
    assert_eq!(arm2.class, "CNetCommandUnpause");
    // 实时门：{0x01,0x02}=WhenIdle（[env+0x2a8] 封锁许可位）。
    assert_eq!(
        war3::netcmd::realtime_admit(0x01),
        Some(war3::netcmd::RealtimeAdmit::WhenIdle)
    );
    assert_eq!(
        war3::netcmd::realtime_admit(0x02),
        Some(war3::netcmd::RealtimeAdmit::WhenIdle)
    );
    // 发送核对账（切换钮支选择=camstate::toggle_branch）。
    assert_eq!(
        war3::camstate::toggle_branch(0),
        war3::camstate::pause_vtables::FN_SEND_PAUSE
    );
    assert_eq!(
        war3::camstate::toggle_branch(1),
        war3::camstate::pause_vtables::FN_SEND_UNPAUSE
    );
}

// ───────── 刀2：镜头平移 tick 命令族（E-0213 面③/面四；本地相机操作面） ─────────

use war3::game_input::{PanCommandRecord, PanFreeze, PanReadings, PanRoute};

fn pan_readings() -> PanReadings {
    PanReadings {
        pan_enabled: true,
        clamp_limit: 4000.0,
        occupied_user: false,
        quickpos_ring_empty: false,
        obj84_getter_zero: false,
    }
}

/// 路径①对局内过三门链：0.5s tween 施加（FUN_6f344750 参数面）。
#[test]
fn pan_tick_applies_tween_in_game() {
    let mut session = booty_session("pan_apply");
    let mut pump = GameInputPump::new();
    let rec = pump.feed(
        &mut session,
        InputEvent::CameraPanTick {
            x: 100.0,
            y: -200.0,
            readings: pan_readings(),
        },
    );
    assert_eq!(rec.family, Family::CameraPanTick);
    assert_eq!(
        rec.outcome,
        Outcome::PanCommand(PanCommandRecord {
            x: 100.0,
            y: -200.0,
            clamped: false,
            route: PanRoute::Tween {
                va: war3::camstate::cam_mgr::FN_PAN_TIMED,
                secs: war3::camstate::PAN_TWEEN_SECS,
            },
        })
    );
    assert_eq!(war3::camstate::PAN_TWEEN_SECS, 0.5);
    assert!(rec.summary().contains("非 CNetCommand"));
}

/// 路径②钳制：DAT_6fb593ec 上限读数供给，超限值对称钳（模型面）。
#[test]
fn pan_tick_clamps_to_supplied_limit() {
    let mut session = booty_session("pan_clamp");
    let mut pump = GameInputPump::new();
    let rec = pump.feed(
        &mut session,
        InputEvent::CameraPanTick {
            x: 5000.0,
            y: -3000.0,
            readings: PanReadings {
                clamp_limit: 100.0,
                ..pan_readings()
            },
        },
    );
    let Outcome::PanCommand(p) = rec.outcome else {
        panic!("应施加：{}", rec.summary());
    };
    assert_eq!(p.x, 100.0);
    assert_eq!(p.y, -100.0);
    assert!(p.clamped);
}

/// 路径③暂停态：三门链未暂停门断（[gs+0x20]!=0——暂停冻结锚①）。
#[test]
fn pan_frozen_while_paused() {
    let mut session = booty_session("pan_pause");
    assert!(matches!(
        session.submit(SessionCommand::Pause),
        CommandResult::Emitted(_)
    ));
    let mut pump = GameInputPump::new();
    let rec = pump.feed(
        &mut session,
        InputEvent::CameraPanTick {
            x: 1.0,
            y: 1.0,
            readings: pan_readings(),
        },
    );
    assert_eq!(rec.outcome, Outcome::PanFrozen(PanFreeze::Paused));
    // 恢复后可再施加（配对）。
    assert!(matches!(
        session.submit(SessionCommand::Unpause),
        CommandResult::Emitted(_)
    ));
    let rec = pump.feed(
        &mut session,
        InputEvent::CameraPanTick {
            x: 1.0,
            y: 1.0,
            readings: pan_readings(),
        },
    );
    assert!(matches!(rec.outcome, Outcome::PanCommand(_)));
}

/// 路径④离局：在局门断（FUN_6f30e9a0()==0——非对局不平移）；门序=
/// 面四（在局门先于未暂停门——离局且暂停旗残留时仍报 NotInGame）。
#[test]
fn pan_frozen_not_in_game_takes_gate_order() {
    let mut session = booty_session("pan_exit");
    assert!(matches!(
        session.submit(SessionCommand::Pause),
        CommandResult::Emitted(_)
    ));
    assert!(matches!(
        session.submit(SessionCommand::ExitToMenu),
        CommandResult::Exited(_)
    ));
    let mut pump = GameInputPump::new();
    let rec = pump.feed(
        &mut session,
        InputEvent::CameraPanTick {
            x: 1.0,
            y: 1.0,
            readings: pan_readings(),
        },
    );
    assert_eq!(rec.outcome, Outcome::PanFrozen(PanFreeze::NotInGame));
}

/// 路径⑤使能门断（DAT_6fbe4fd0==0 读数）。
#[test]
fn pan_frozen_disabled() {
    let mut session = booty_session("pan_disabled");
    let mut pump = GameInputPump::new();
    let rec = pump.feed(
        &mut session,
        InputEvent::CameraPanTick {
            x: 1.0,
            y: 1.0,
            readings: PanReadings {
                pan_enabled: false,
                ..pan_readings()
            },
        },
    );
    assert_eq!(rec.outcome, Outcome::PanFrozen(PanFreeze::Disabled));
}

/// 四臂门链 raw 谓词全组合（FUN_6f27d450 档文原样：或——唯一假组合=
/// 全零；泵路径会话臂恒真→备用时长支在会话路径不可达）。
#[test]
fn pan_apply_tween_predicate_full_domain() {
    for occupied in [false, true] {
        for alive in [false, true] {
            for quickpos_empty in [false, true] {
                for obj84_zero in [false, true] {
                    let got = war3::game_input::pan_apply_tween(
                        occupied,
                        alive,
                        quickpos_empty,
                        obj84_zero,
                    );
                    assert_eq!(
                        got,
                        occupied || alive || quickpos_empty || obj84_zero,
                        "({occupied},{alive},{quickpos_empty},{obj84_zero})"
                    );
                }
            }
        }
    }
    assert!(!war3::game_input::pan_apply_tween(
        false, false, false, false
    ));
}

/// 平移族契约行：锚链与 camstate 单一源对合（事件键/tick 门/施加体/
/// tween 体/第二级）。
#[test]
fn pan_contract_row_anchors_camstate() {
    let row = &war3::game_input::INPUT_CONTRACT[1];
    assert_eq!(row.family, Family::CameraPanTick);
    assert_eq!(row.evidence, &["E-0213"]);
    let vas: Vec<u32> = row.chain.iter().map(|(_, va)| *va).collect();
    for canon in [
        war3::camstate::EVT_PAN_TICK,
        war3::camstate::pan_gates::FN_PAN_TICK_GATE,
        war3::camstate::pan_gates::FN_PAN_APPLY,
        war3::camstate::cam_mgr::FN_PAN_TIMED,
        war3::camstate::pan_gates::FN_PAN_SECOND,
    ] {
        assert!(vas.contains(&canon), "缺锚 0x{canon:08x}");
    }
    // 在局门（面四首门）与未暂停门归属体在链注记（FN_IN_GAME_GATE 常量在档）。
    assert_eq!(war3::camstate::pan_gates::FN_IN_GAME_GATE, 0x6f30_e9a0);
}
