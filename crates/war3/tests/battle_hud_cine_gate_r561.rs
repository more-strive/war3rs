//! ShowInterface 显隐发射链产品模型层核验（可写刀⑥消费——E-0328 增补
//! 三十七〔补间链站级取证五面〕；BATTLE-CINEWIRE-W R561，2026-12-19）。
//!
//! 证据契约（在库，零新取证——纯消费）：`docs/evidence/e0328.md` 增补
//! 三十七＋battle 台账 R558 节＋探针摘要
//! `evidence/summaries/e0328-cinegate-ev31.txt`（sha256
//! `0170fd4674792fe50533d015c698a74427d850dd06457d986bb351c1938e2a7e`·
//! 3453B 纯 LF——**git show HEAD blob 权威面读**，skip-worktree 盲区沿守）。
//! 产品承载＝`game_hud/cine_gate.rs`（journal 六站精化＋帧级 alpha 写面
//! 原语＋CFadeTimer 补间记录面＋id0x1e 完成桩）＋
//! `HudRuntime::apply_fade_complete`（完成链消费）。
//!
//! 消费面四条＝①`FUN_6f09ca50` 写面原语（`[+0xac]` 帧 alpha 字节写站＋
//! Unchanged 门＝arg2==0∧当前==arg1→no-op）；②journal 六站（显示支
//! `[+0x41c]/[+0x424]`=(0xff,0)·`[+0x400]`=(0,0)；隐藏支 X 形互反）＋
//! 辅助体站定谳（SetMultiboard/SetLeaderboard 重挂·隐藏支 vt+0xd0 直隐）；
//! ③三帧计数承载落位（显示支 direct 形 `[+0x428]/[+0x3ec]/[+0x3f0]/
//! [+0x3e4]` 各随 `+0x90=1`/`vt+0x68`）；④完成链闭链（CFadeTimer tick→
//! alpha 求值→超时→收尾→完成事件尾跳→CGameUI vt[3]→id0x1e 桩）。
//!
//! 显式输入边界（沿留不猜）：帧槽偏移到帧名映射未证＝不推断；f32→字节
//! 转换指令未转录＝alpha 求值 f32 公式面承载（端点 0/255 钉值·中点不钉）；
//! state==2 忙态语义名未证＝域窗；tick 分派机 `FUN_6f057d50` 桶循环＝
//! timer 域沿留（R558 未决①）；+0x374 异形通道类名未证；glue
//! `cine_state.rs` 头注勘正段＝menu 域窗件零触碰（R557 沿留⑤）。
//!
//! `--nocapture` 输出 `CINEWIRE` 行。

mod common;

use std::path::Path;

use war3::game_hud::cine_gate::{
    frame_alpha_unchanged, gate_first_frame, show_interface_ops, FadeTweenRecord, FirstFrameGate,
    ShowInterfaceOp, CGAMEUI_VT3_DISPATCH_VA, EVENT30_STUB_VA, EVENT_BLOCK_VA, FADE_EVAL_VA,
    FADE_FINISH_VA, FADE_REGISTER_VA, FADE_RESET_VA, FADE_TICK_VA, FADE_TIMER_VT_VA,
    FADE_TWEEN_DOWN_VA, FADE_TWEEN_UP_VA, FRAME_ALPHA_APPLY_VA, FRAME_SLOT_3A8, FRAME_SLOT_3AC,
    FRAME_SLOT_3E4, FRAME_SLOT_3EC, FRAME_SLOT_3F0, FRAME_SLOT_400, FRAME_SLOT_41C, FRAME_SLOT_424,
    FRAME_SLOT_428, HIDE_LEADERBOARD_STUB_VA, HIDE_MULTIBOARD_STUB_VA, SHOW_LEADERBOARD_VA,
    SHOW_MULTIBOARD_VA, TWEEN_PAIR_CALL_FADEIN_VA, TWEEN_PAIR_CALL_FADEOUT_VA,
    TWEEN_PAIR_LOAD_FADEIN_VA, TWEEN_PAIR_LOAD_FADEOUT_VA, TW_STATE_BUSY2,
};
use war3::game_hud::{HudAssetContext, HudRuntime};
use war3::game_session::{LoadPolicy, LoadSession, StartOutcome};
use war3::world_runtime::misc_ui_flow::CinematicUiState;
use war3::world_runtime::misc_ui_flow::{
    INTERFACE_FADEIN, INTERFACE_FADEOUT, INTERFACE_HIDDEN, INTERFACE_SHOWN,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const DOTA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/DotA v6.83d.w3x"
);

/// 真档会话（r468 同形；语料缺失 panic 不静默绿）。
fn bound_runtime() -> HudRuntime {
    let path = Path::new(DOTA);
    assert!(path.exists(), "缺基准语料 DotA v6.83d.w3x");
    let policy = LoadPolicy {
        base_files: &["war3map.w3i"],
    };
    let session = match LoadSession::new(path, policy).run() {
        StartOutcome::Started(s) => s,
        other => panic!("DotA 会话链应 Started：{other:?}"),
    };
    match HudRuntime::bind(&session, HudAssetContext::new(CORPUS)) {
        Ok(rt) => rt,
        Err(e) => panic!("绑定失败：{e}"),
    }
}

fn sha256_hex(rel: &str) -> String {
    let repo = env!("CARGO_MANIFEST_DIR");
    let out = std::process::Command::new("git")
        .args(["show", &format!("HEAD:{rel}")])
        .current_dir(repo)
        .output()
        .expect("git show HEAD（隔离树须有基线提交）");
    assert!(
        out.status.success(),
        "git show HEAD:{rel} 失败：{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let digest = crate::common::sha256(&out.stdout);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// S0 摘要锚（HEAD blob 权威面＝R558 探针摘要登记 sha）。
#[test]
fn cinewire_summary_anchor() {
    let got = sha256_hex("evidence/summaries/e0328-cinegate-ev31.txt");
    assert_eq!(
        got, "0170fd4674792fe50533d015c698a74427d850dd06457d986bb351c1938e2a7e",
        "增补三十七探针摘要 sha 锚（R558 登记值）"
    );
    // 常量钉值面（增补三十七 E1–E3）。
    assert_eq!(FRAME_ALPHA_APPLY_VA, 0x6f09_ca50, "写面原语体");
    assert_eq!(FADE_TICK_VA, 0x6f33_1f70, "tick 体（vt slot3）");
    assert_eq!(FADE_TIMER_VT_VA, 0x6f98_99c8, "CFadeTimer vt");
    assert_eq!(FADE_EVAL_VA, 0x6f32_2430, "alpha 求值体");
    assert_eq!(FADE_FINISH_VA, 0x6f33_e070, "收尾体");
    assert_eq!(FADE_RESET_VA, 0x6f31_c250, "复位族");
    assert_eq!(FADE_REGISTER_VA, 0x6f7c_0480, "注册原语");
    assert_eq!(FADE_TWEEN_UP_VA, 0x6f32_22b0, "补间上行体");
    assert_eq!(FADE_TWEEN_DOWN_VA, 0x6f32_25f0, "补间下行体");
    assert_eq!(SHOW_MULTIBOARD_VA, 0x6f35_6bf0, "SetMultiboard 重挂体");
    assert_eq!(SHOW_LEADERBOARD_VA, 0x6f35_6900, "SetLeaderboard 重挂体");
    assert_eq!(HIDE_MULTIBOARD_STUB_VA, 0x6f35_6773, "隐藏支直隐站");
    assert_eq!(HIDE_LEADERBOARD_STUB_VA, 0x6f35_6785, "隐藏支直隐站");
    assert_eq!(EVENT_BLOCK_VA, 0x6fb6_9678, "全局事件块");
    assert_eq!(CGAMEUI_VT3_DISPATCH_VA, 0x6f35_19c0, "vt[3] 分派体");
    assert_eq!(EVENT30_STUB_VA, 0x6f35_1980, "id0x1e 桩");
    eprintln!("CINEWIRE S0 summary sha + const pins ok");
}

/// S1 journal 六站＋辅助体站＋站址序（增补三十七 E4/E5）。
#[test]
fn cinewire_journal_six_alpha_stations() {
    // 显示支 fade≤0：三站 (0xff,0)×2＋(0,0)。
    let show = show_interface_ops(&CinematicUiState::default(), true, 0.0);
    assert_eq!(
        show.iter()
            .filter(|o| matches!(o, ShowInterfaceOp::FrameAlphaCall { .. }))
            .count(),
        3,
        "显示支帧级 alpha 三站"
    );
    assert!(show.contains(&ShowInterfaceOp::FrameAlphaCall {
        slot_off: FRAME_SLOT_41C,
        alpha: 0xff,
        force: false
    }));
    assert!(show.contains(&ShowInterfaceOp::FrameAlphaCall {
        slot_off: FRAME_SLOT_424,
        alpha: 0xff,
        force: false
    }));
    assert!(show.contains(&ShowInterfaceOp::FrameAlphaCall {
        slot_off: FRAME_SLOT_400,
        alpha: 0,
        force: false
    }));
    // 隐藏支 fade≤0：X 形互反 (0,0)×2＋(0xff,0)。
    let hide = show_interface_ops(&CinematicUiState::default(), false, 0.0);
    assert_eq!(
        hide.iter()
            .filter(|o| matches!(o, ShowInterfaceOp::FrameAlphaCall { .. }))
            .count(),
        3,
        "隐藏支帧级 alpha 三站"
    );
    assert!(hide.contains(&ShowInterfaceOp::FrameAlphaCall {
        slot_off: FRAME_SLOT_41C,
        alpha: 0,
        force: false
    }));
    assert!(hide.contains(&ShowInterfaceOp::FrameAlphaCall {
        slot_off: FRAME_SLOT_424,
        alpha: 0,
        force: false
    }));
    assert!(hide.contains(&ShowInterfaceOp::FrameAlphaCall {
        slot_off: FRAME_SLOT_400,
        alpha: 0xff,
        force: false
    }));
    // 辅助体站：显示支重挂两站／隐藏支 vt+0xd0 直隐两站。
    assert!(show.contains(&ShowInterfaceOp::FrameGuardCall {
        slot_off: FRAME_SLOT_3AC,
        va: SHOW_MULTIBOARD_VA
    }));
    assert!(show.contains(&ShowInterfaceOp::FrameGuardCall {
        slot_off: FRAME_SLOT_3A8,
        va: SHOW_LEADERBOARD_VA
    }));
    assert!(hide.contains(&ShowInterfaceOp::FrameVt {
        slot_off: FRAME_SLOT_3AC,
        vt_off: 0xd0
    }));
    assert!(hide.contains(&ShowInterfaceOp::FrameVt {
        slot_off: FRAME_SLOT_3A8,
        vt_off: 0xd0
    }));
    // 站址序：显示支 [0x428](0x5ee)→帧级三站(0x5fe..)→minimap(0x658)→
    // 三帧(0x683..)→辅助重挂(0x6bd..)。
    let idx = |ops: &[ShowInterfaceOp], pred: &dyn Fn(&ShowInterfaceOp) -> bool| {
        ops.iter().position(pred)
    };
    let show_pos_428 = idx(&show, &|o| {
        matches!(
            o,
            ShowInterfaceOp::FrameByte90Vt {
                slot_off: FRAME_SLOT_428,
                value: 1,
                vt_off: 0x68
            }
        )
    })
    .expect("[+0x428] direct 形");
    let show_pos_alpha_head = idx(&show, &|o| {
        matches!(
            o,
            ShowInterfaceOp::FrameAlphaCall {
                slot_off: FRAME_SLOT_41C,
                ..
            }
        )
    })
    .expect("[+0x41c]");
    let show_pos_minimap = idx(&show, &|o| {
        matches!(o, ShowInterfaceOp::MinimapFace { write_624: 1, .. })
    })
    .expect("minimap");
    let show_pos_trio = idx(&show, &|o| {
        matches!(
            o,
            ShowInterfaceOp::FrameByte90Vt {
                slot_off: FRAME_SLOT_3EC,
                value: 1,
                vt_off: 0x68
            }
        )
    })
    .expect("[+0x3ec] direct 形");
    let show_pos_guard = idx(&show, &|o| {
        matches!(
            o,
            ShowInterfaceOp::FrameGuardCall {
                slot_off: FRAME_SLOT_3AC,
                ..
            }
        )
    })
    .expect("辅助重挂");
    assert!(show_pos_428 < show_pos_alpha_head, "0x5ee<0x5fe");
    assert!(show_pos_alpha_head < show_pos_minimap, "0x5fe..<0x658");
    assert!(show_pos_minimap < show_pos_trio, "0x658<0x683");
    assert!(show_pos_trio < show_pos_guard, "0x683<0x6bd");
    // 隐藏支站址序：三帧(0x73a..)→辅助直隐(0x773..)→根 alpha 域(0x868)→
    // [+0x428](0x88b)→帧级三站(0x898..)。
    let hide_pos_trio = idx(&hide, &|o| {
        matches!(
            o,
            ShowInterfaceOp::FrameByte90Vt {
                slot_off: FRAME_SLOT_3EC,
                value: 0,
                vt_off: 0x64
            }
        )
    })
    .expect("隐藏支三帧");
    let hide_pos_guard = idx(&hide, &|o| {
        matches!(
            o,
            ShowInterfaceOp::FrameVt {
                slot_off: FRAME_SLOT_3AC,
                vt_off: 0xd0
            }
        )
    })
    .expect("辅助直隐");
    let hide_pos_428 = idx(&hide, &|o| {
        matches!(
            o,
            ShowInterfaceOp::FrameByte90Vt {
                slot_off: FRAME_SLOT_428,
                value: 0,
                vt_off: 0x64
            }
        )
    })
    .expect("[+0x428]");
    let hide_pos_alpha_head = idx(&hide, &|o| {
        matches!(
            o,
            ShowInterfaceOp::FrameAlphaCall {
                slot_off: FRAME_SLOT_41C,
                ..
            }
        )
    })
    .expect("[+0x41c]");
    assert!(hide_pos_trio < hide_pos_guard, "0x73a<0x773");
    assert!(hide_pos_guard < hide_pos_428, "0x773<0x88b");
    assert!(hide_pos_428 < hide_pos_alpha_head, "0x88b<0x898");
    // 补间支隔站形载/调站对（fade>0 两支）。
    let fadein = show_interface_ops(&CinematicUiState::default(), true, 0.5);
    assert!(fadein.contains(&ShowInterfaceOp::TweenArm {
        va: 0x6f32_2330,
        pair_load_va: TWEEN_PAIR_LOAD_FADEIN_VA,
        pair_call_va: TWEEN_PAIR_CALL_FADEIN_VA
    }));
    let fadeout = show_interface_ops(&CinematicUiState::default(), false, 0.5);
    assert!(fadeout.contains(&ShowInterfaceOp::TweenArm {
        va: 0x6f32_2670,
        pair_load_va: TWEEN_PAIR_LOAD_FADEOUT_VA,
        pair_call_va: TWEEN_PAIR_CALL_FADEOUT_VA
    }));
    eprintln!(
        "CINEWIRE S1 journal six alpha stations + guards + site order ok (show n={} hide n={})",
        show.len(),
        hide.len()
    );
}

/// S2 写面原语 Unchanged 门真值表（E1：arg2==0∧当前==arg1→no-op）。
#[test]
fn cinewire_frame_alpha_unchanged_gate() {
    assert!(
        frame_alpha_unchanged(0x7f, 0x7f, false),
        "force=0 且同值→no-op"
    );
    assert!(
        !frame_alpha_unchanged(0x7f, 0x7f, true),
        "force=1→施写（门只看 arg2==0）"
    );
    assert!(!frame_alpha_unchanged(0x00, 0xff, false), "异值→施写");
    assert!(frame_alpha_unchanged(0, 0, false), "0/0 端点同值→no-op");
    assert!(
        frame_alpha_unchanged(0xff, 0xff, false),
        "0xff 端点同值→no-op（id30 桩 panel_gate 反向：==0xff 不施隐）"
    );
    eprintln!("CINEWIRE S2 unchanged gate ok");
}

/// S3 CFadeTimer 补间记录面（E2 六字段＋门三件＋E3 求值/超时/收尾/完成事件）。
#[test]
fn cinewire_fade_tween_record_model() {
    // 门三件（逐门链·返回首个未过门）。
    assert_eq!(
        war3::game_hud::cine_gate::FadeTweenRecord::request_gate(0, 1.0, 0),
        war3::game_hud::cine_gate::TweenRequestGate::FrameEmpty,
        "帧柄空门"
    );
    assert_eq!(
        war3::game_hud::cine_gate::FadeTweenRecord::request_gate(0x400, 0.0, 0),
        war3::game_hud::cine_gate::TweenRequestGate::ZeroDuration,
        "时长==0.0f 等值门（机读 0.0f=00000000）"
    );
    assert_eq!(
        war3::game_hud::cine_gate::FadeTweenRecord::request_gate(0x400, 1.0, TW_STATE_BUSY2),
        war3::game_hud::cine_gate::TweenRequestGate::BusyFinish,
        "忙态==2 门"
    );
    assert_eq!(
        war3::game_hud::cine_gate::FadeTweenRecord::request_gate(0x400, 1.0, 0),
        war3::game_hud::cine_gate::TweenRequestGate::Accepted
    );
    // alpha 求值：state0 上行／state1 下行（端点钉值·f32 面）。
    let up = FadeTweenRecord {
        start_ms: 100.0,
        duration_ms: 10.0,
        state: 0,
        frame_slot_off: 0x400,
        callback_va: 0x6f35_6480,
        tag: 0x1e,
    };
    let down = FadeTweenRecord { state: 1, ..up };
    assert_eq!(up.eval_alpha(100.0), 0.0, "t=start→p=0→上行 0.0");
    assert_eq!(up.eval_alpha(110.0), 255.0, "t=end→p=1→上行 255.0");
    assert_eq!(down.eval_alpha(100.0), 255.0, "t=start→p=0→下行 255.0");
    assert_eq!(down.eval_alpha(110.0), 0.0, "t=end→p=1→下行 0.0");
    assert_eq!(
        up.eval_alpha(105.0),
        127.5,
        "中点 f32 公式面（255.0×0.5·字节化未转录不钉）"
    );
    assert_eq!(up.eval_alpha(0.0), 0.0, "钳下界（p=0）");
    assert_eq!(up.eval_alpha(1000.0), 255.0, "钳上界（p=1）");
    // 超时判别（now>start+duration）。
    assert!(!up.expired(109.9));
    assert!(!up.expired(110.0), "恰等不超时");
    assert!(up.expired(110.0001));
    // 收尾终值（state 门）。
    assert_eq!(up.finish_alpha(), Some((0xff, false)), "state0→(0xff,0)");
    assert_eq!(down.finish_alpha(), Some((0, false)), "state1→(0,0)");
    let busy = FadeTweenRecord {
        state: TW_STATE_BUSY2,
        ..up
    };
    assert_eq!(busy.finish_alpha(), None, "state==2 早退");
    // 完成事件分派门（arg≠0∧回调非空→tag）。
    assert_eq!(up.finish_event(true), Some(0x1e), "完成事件 tag=id 0x1e");
    assert_eq!(up.finish_event(false), None, "arg==0 不派发");
    let no_cb = FadeTweenRecord {
        callback_va: 0,
        ..up
    };
    assert_eq!(no_cb.finish_event(true), None, "回调空不派发");
    eprintln!("CINEWIRE S3 fade tween record model ok");
}

/// S4 完成链端到端（HudRuntime::apply_fade_complete·id0x1e 桩语义）。
#[test]
fn cinewire_fade_complete_end_to_end() {
    let mut hud = bound_runtime();
    assert!(!hud.cinematic_panel_visible(), "ctor 隐藏初值");
    // fadein 补间完成（态 2）：桩写回 4（shown）＋panel_gate alpha 0≠0xff→
    // 施隐（引擎显示支同向）。
    let mut ui = CinematicUiState::default();
    ui.interface_state = INTERFACE_FADEIN;
    let (written, hidden) = hud.apply_fade_complete(&mut ui, 0);
    assert_eq!(written, INTERFACE_SHOWN, "态 2→4 写回");
    assert!(hidden, "panel_gate 帧 alpha 0≠0xff→施隐");
    assert!(!hud.cinematic_panel_visible(), "面板隐翻面（vt+0xd0 同向）");
    // fadeout 补间完成（态 1）：桩写回 3（hidden）＋施隐。
    ui.interface_state = INTERFACE_FADEOUT;
    let (written2, hidden2) = hud.apply_fade_complete(&mut ui, 0);
    assert_eq!(written2, INTERFACE_HIDDEN, "其余态→3 写回");
    assert!(hidden2, "panel_gate 施隐");
    assert!(!hud.cinematic_panel_visible());
    // 上行终值（alpha 0xff）：panel_gate 不过→不施隐（幂等显隐面不动）。
    ui.interface_state = INTERFACE_FADEIN;
    hud.apply_cinematic_visibility(true);
    let (written3, hidden3) = hud.apply_fade_complete(&mut ui, 0xff);
    assert_eq!(written3, INTERFACE_SHOWN);
    assert!(!hidden3, "帧 alpha==0xff→panel_gate 不过");
    assert!(hud.cinematic_panel_visible(), "显隐面不动");
    // gate 首帧门注记精化（完成站已证 R558）。
    let (_, why) = gate_first_frame(INTERFACE_FADEIN);
    assert!(
        why.contains("proven R558"),
        "Unchanged 注记随完成链闭链更新"
    );
    assert_eq!(
        gate_first_frame(INTERFACE_FADEIN).0,
        FirstFrameGate::Unchanged,
        "首帧门决策不变（完成迁移是完成时点语义）"
    );
    eprintln!("CINEWIRE S4 fade complete end-to-end ok");
}

/// S5 X 形互反对拍（journal 六站与 R556 极性裁定自洽）＋state 常量域。
#[test]
fn cinewire_x_cross_polarity() {
    let show = show_interface_ops(&CinematicUiState::default(), true, 0.0);
    let hide = show_interface_ops(&CinematicUiState::default(), false, 0.0);
    let alpha_of = |ops: &[ShowInterfaceOp], slot: u32| -> Option<u8> {
        ops.iter().find_map(|o| match o {
            ShowInterfaceOp::FrameAlphaCall {
                slot_off: s, alpha, ..
            } if *s == slot => Some(*alpha),
            _ => None,
        })
    };
    for &slot in &[FRAME_SLOT_41C, FRAME_SLOT_424, FRAME_SLOT_400] {
        let a = alpha_of(&show, slot).expect("显示支站");
        let b = alpha_of(&hide, slot).expect("隐藏支站");
        assert_ne!(a, b, "[+{slot:#x}] X 形互反");
    }
    assert_eq!(
        alpha_of(&hide, FRAME_SLOT_400),
        Some(0xff),
        "隐藏支 [0x400] alpha 0xff＝面板显（vt+0xd4 同向·R556 极性）"
    );
    assert_eq!(
        alpha_of(&show, FRAME_SLOT_400),
        Some(0),
        "显示支 [0x400] alpha 0＝面板隐（vt+0xd0 同向）"
    );
    // state 常量域（0=上行/1=下行/2=忙态锁）。
    assert_eq!(war3::game_hud::cine_gate::TW_STATE_UP, 0);
    assert_eq!(war3::game_hud::cine_gate::TW_STATE_DOWN, 1);
    assert_eq!(war3::game_hud::cine_gate::TW_STATE_BUSY2, 2);
    eprintln!("CINEWIRE S5 x-cross polarity ok");
}

/// S6 帧槽常量补录钉值（增补三十七 E4 六站槽＋辅助体槽）。
#[test]
fn cinewire_frame_slot_pins() {
    assert_eq!(FRAME_SLOT_41C, 0x41c);
    assert_eq!(FRAME_SLOT_424, 0x424);
    assert_eq!(FRAME_SLOT_3AC, 0x3ac);
    assert_eq!(FRAME_SLOT_3A8, 0x3a8);
    assert_eq!(FRAME_SLOT_3EC, 0x3ec);
    assert_eq!(FRAME_SLOT_3F0, 0x3f0);
    assert_eq!(FRAME_SLOT_3E4, 0x3e4);
    assert_eq!(FRAME_SLOT_400, 0x400);
    assert_eq!(FRAME_SLOT_428, 0x428);
    eprintln!("CINEWIRE S6 frame slot pins ok");
}
