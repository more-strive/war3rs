//! 三帧族消费接线核验（R560 沿留⑤消费——E-0328 增补三十八③〔帧族
//! 业务名定谳〕；BATTLE-CINEWIRE-W 续棒 R562，2026-12-19）。
//!
//! 证据契约（在库，零新取证——纯消费）：`docs/evidence/e0328.md` 增补
//! 三十八（R560 BATTLE-CINEGATE-EV 续棒落库 cf5d3c99d）＋battle 台账
//! R560 节＋探针摘要 `evidence/summaries/e0328-cinegate-ev32.txt`
//! （sha256 `5d75a8696697e23d10ed3500df1fca7d7766b19cd0b5e48d3d3fcb43e993695a`
//! ·3536B 纯 LF——**git show HEAD blob 权威面读**）。产品承载＝
//! `game_hud/cine_gate.rs` R562 增量（帧族类名定谳常量＋CGameUI ctor
//! 建帧槽序记录面＋tick 入参门 tag 语义原语）。
//!
//! 消费面＝①三帧槽 `[+0x3ec]/[+0x3f0]/[+0x3e4]`＝CSimpleMessageFrame
//! （ctor/vt/CGameUI.cpp@0x194 断言锚三连）②`[+0x41c]/[+0x424]`＝CFrame
//! （vt 单源复用 frame_slot14::CFRAME_BASE_VT）③`[+0x428]`='SimpleConsole'
//! 名串锚④`[+0x374]`＝CSimpleFadeTimer 两类分立⑤CGameUI ctor 七帧存槽
//! 站址序⑥R560 定谳① tick 门 tag==0→proceed。
//!
//! 显式输入边界（沿留不猜）：三帧族**实例序/显示位置/内容写方映射未证**
//! ＝不推断（R560 类名走 ctor 名字串/RTTI 锚·实例序无锚）；`+0x90`/
//! `vt+0x68-64` 对偶语义名未证＝R560 未决②；`[+0x428]` SimpleConsole 走
//! `vt+0x68/64` 显隐原语到产品 flags 位映射未证＝不接 CinematicPanel
//! 同族消费；glue `cine_state.rs` 头注勘正段维持（menu 域窗件零触碰）。
//!
//! `--nocapture` 输出 `CINEWIRE2` 行。

mod common;

use std::path::Path;

use war3::game_hud::cine_gate::{
    cgameui_ctor_frame_slots, show_interface_ops, tick_proceeds, CgameuiSlotFrameClass,
    CFRAME_BODY_VA, CFRAME_SHELL_VA, CGAMEUI_CTOR_VA, CGAMEUI_SLOT_STORE_374,
    CGAMEUI_SLOT_STORE_3E4, CGAMEUI_SLOT_STORE_3EC, CGAMEUI_SLOT_STORE_3F0, CGAMEUI_SLOT_STORE_41C,
    CGAMEUI_SLOT_STORE_424, CGAMEUI_SLOT_STORE_428, FRAME_SLOT_3E4, FRAME_SLOT_3EC, FRAME_SLOT_3F0,
    FRAME_SLOT_3F4, FRAME_SLOT_41C, FRAME_SLOT_424, FRAME_SLOT_428, SHOW_INTERFACE_VA,
    SIMPLE_CONSOLE_NAME_VA, SIMPLE_FADE_TIMER_CTOR_VA, SIMPLE_FADE_TIMER_EMBEDDED_VT_VA,
    SIMPLE_FADE_TIMER_EVAL_VA, SIMPLE_FADE_TIMER_TICK_VA, SIMPLE_FADE_TIMER_VT_VA,
    SIMPLE_MESSAGE_FRAME_CTOR_VA, SIMPLE_MESSAGE_FRAME_VT_VA, TWEEN_CHANNEL_374_OFF, TW_TAG_OFF,
};
use war3::world_runtime::misc_ui_flow::CinematicUiState;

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

/// S0 摘要锚（HEAD blob 权威面＝R560 探针摘要登记 sha）＋常量钉值面。
#[test]
fn cinewire2_summary_anchor() {
    let got = sha256_hex("evidence/summaries/e0328-cinegate-ev32.txt");
    assert_eq!(
        got, "5d75a8696697e23d10ed3500df1fca7d7766b19cd0b5e48d3d3fcb43e993695a",
        "增补三十八探针摘要 sha 锚（R560 登记值）"
    );
    // 帧族类名定谳常量（增补三十八③）。
    assert_eq!(SIMPLE_MESSAGE_FRAME_CTOR_VA, 0x6f0c_1ac0, "SMF ctor");
    assert_eq!(SIMPLE_MESSAGE_FRAME_VT_VA, 0x6f95_cf38, "SMF vt");
    assert_eq!(SIMPLE_CONSOLE_NAME_VA, 0x6f98_c594, "SimpleConsole 名串");
    assert_eq!(CFRAME_SHELL_VA, 0x6f0a_1760, "CFrame 分配壳");
    assert_eq!(CFRAME_BODY_VA, 0x6f0a_0b80, "CFrame 体");
    assert_eq!(SIMPLE_FADE_TIMER_VT_VA, 0x6f98_993c, "CSFT 主 vt");
    assert_eq!(
        SIMPLE_FADE_TIMER_EMBEDDED_VT_VA, 0x6f98_99ac,
        "CSFT 内嵌 CEventTimer vt"
    );
    assert_eq!(SIMPLE_FADE_TIMER_CTOR_VA, 0x6f31_8330, "CSFT ctor");
    assert_eq!(SIMPLE_FADE_TIMER_TICK_VA, 0x6f33_1fc0, "CSFT tick");
    assert_eq!(SIMPLE_FADE_TIMER_EVAL_VA, 0x6f32_24e0, "CSFT 求值体");
    assert_eq!(CGAMEUI_CTOR_VA, 0x6f34_9fa0, "CGameUI ctor extent 头");
    assert_eq!(SHOW_INTERFACE_VA, 0x6f35_6480, "ShowInterface 体（EV3）");
    eprintln!("CINEWIRE2 S0 summary sha + const pins ok");
}

/// S1 CGameUI ctor 建帧槽序七站对拍（增补三十八③·站址序）。
#[test]
fn cinewire2_ctor_frame_slot_order() {
    let slots = cgameui_ctor_frame_slots();
    assert_eq!(slots.len(), 7, "七帧存槽站");
    // 站址序＝ctor 体内装配序（升序）。
    let stas: Vec<u32> = slots.iter().map(|s| s.station_va).collect();
    let mut sorted = stas.clone();
    sorted.sort_unstable();
    assert_eq!(stas, sorted, "站址序升序＝装配序");
    // 逐站钉值（增补三十八③站址表）。
    let expect: [(u32, u32, CgameuiSlotFrameClass); 7] = [
        (
            CGAMEUI_SLOT_STORE_424,
            FRAME_SLOT_424,
            CgameuiSlotFrameClass::CFrame,
        ),
        (
            CGAMEUI_SLOT_STORE_428,
            FRAME_SLOT_428,
            CgameuiSlotFrameClass::SimpleConsole,
        ),
        (
            CGAMEUI_SLOT_STORE_41C,
            FRAME_SLOT_41C,
            CgameuiSlotFrameClass::CFrame,
        ),
        (
            CGAMEUI_SLOT_STORE_374,
            TWEEN_CHANNEL_374_OFF,
            CgameuiSlotFrameClass::SimpleFadeTimer,
        ),
        (
            CGAMEUI_SLOT_STORE_3E4,
            FRAME_SLOT_3E4,
            CgameuiSlotFrameClass::SimpleMessageFrame,
        ),
        (
            CGAMEUI_SLOT_STORE_3F0,
            FRAME_SLOT_3F0,
            CgameuiSlotFrameClass::SimpleMessageFrame,
        ),
        (
            CGAMEUI_SLOT_STORE_3EC,
            FRAME_SLOT_3EC,
            CgameuiSlotFrameClass::SimpleMessageFrame,
        ),
    ];
    let bare: [(u32, u32, CgameuiSlotFrameClass); 7] = [
        (0x6f34_a79e, 0x424, CgameuiSlotFrameClass::CFrame),
        (0x6f34_a884, 0x428, CgameuiSlotFrameClass::SimpleConsole),
        (0x6f34_a94a, 0x41c, CgameuiSlotFrameClass::CFrame),
        (0x6f34_a9fb, 0x374, CgameuiSlotFrameClass::SimpleFadeTimer),
        (
            0x6f34_af61,
            0x3e4,
            CgameuiSlotFrameClass::SimpleMessageFrame,
        ),
        (
            0x6f34_b060,
            0x3f0,
            CgameuiSlotFrameClass::SimpleMessageFrame,
        ),
        (
            0x6f34_b27b,
            0x3ec,
            CgameuiSlotFrameClass::SimpleMessageFrame,
        ),
    ];
    for (i, (sta, off, cls)) in expect.iter().enumerate() {
        assert_eq!(*sta, bare[i].0, "站 {i} 常量与登记值对合");
        let s = &slots[i];
        assert_eq!(
            (s.station_va, s.slot_off, s.class),
            (*sta, *off, *cls),
            "站 {i} 记录面三元组"
        );
    }
    // 类域计数（3 SMF＋2 CFrame＋1 Console＋1 CSFT）。
    let smf = slots
        .iter()
        .filter(|s| s.class == CgameuiSlotFrameClass::SimpleMessageFrame)
        .count();
    assert_eq!(smf, 3, "CSimpleMessageFrame 三实例槽");
    eprintln!("CINEWIRE2 S1 ctor frame slot order ok (7 stations)");
}

/// S2 CFrame vt 单源恒等（frame_slot14::CFRAME_BASE_VT＝R560 同表）。
#[test]
fn cinewire2_cframe_vt_single_source() {
    assert_eq!(
        war3::game_hud::frame_slot14::CFRAME_BASE_VT,
        0x6f95_a760,
        "CFrame 基表单源（E-0333 既档＝R560 同表·不另立常量）"
    );
    eprintln!("CINEWIRE2 S2 cframe vt single source ok");
}

/// S3 journal 三帧站槽∈SMF 槽集（R561 direct 形三站×R560 类名定谳对合）。
#[test]
fn cinewire2_journal_trio_slots_are_smf() {
    let show = show_interface_ops(&CinematicUiState::default(), true, 0.0);
    let hide = show_interface_ops(&CinematicUiState::default(), false, 0.0);
    let smf_slots = [FRAME_SLOT_3EC, FRAME_SLOT_3F0, FRAME_SLOT_3E4];
    for ops in [&show, &hide] {
        for o in ops {
            if let war3::game_hud::cine_gate::ShowInterfaceOp::FrameByte90Vt { slot_off, .. } = o {
                if *slot_off != FRAME_SLOT_428 {
                    assert!(
                        smf_slots.contains(slot_off),
                        "journal [0x90/vt] 站槽 {slot_off:#x}∈SMF 三槽集"
                    );
                }
            }
        }
    }
    // 三帧组 direct 形两支同槽集（X 形互反值域不重）。
    eprintln!("CINEWIRE2 S3 journal trio slots are SMF ok");
}

/// S4 tick 入参门 tag 语义（R560 定谳①：tag==0→proceed）＋tag 槽钉值。
#[test]
fn cinewire2_tick_gate_tag_semantics() {
    assert!(tick_proceeds(0), "tag==0（ShowInterface 补间族）→proceed");
    assert!(!tick_proceeds(0x1e), "tag≠0 事件臂注册者→tick 早退");
    assert!(!tick_proceeds(2), "CBuffIndicator tag2 同族早退域");
    assert_eq!(TW_TAG_OFF, 0x40, "tag 槽（CFadeTimer +0x40）");
    assert_eq!(TWEEN_CHANNEL_374_OFF, 0x374, "CSimpleFadeTimer 通道");
    assert_eq!(FRAME_SLOT_3F4, 0x3f4, "0x3f4 槽仍无映射（不推断）");
    eprintln!("CINEWIRE2 S4 tick gate tag semantics ok");
}
