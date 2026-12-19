//! HUD 显隐四态发射门核验（可写刀②消费——E-0328 增补四③〔ShowInterface
//! `FUN_6f356480` 体级与显隐写入面〕；DOTA-CINEGATE-W R468，2026-12-17）。
//!
//! 证据契约（在库，零新取证——纯消费）：`docs/evidence/e0328.md` 增补四③
//! ＋⑥（CinematicUiState 记录面「全 crates 无 HUD 消费」缺口＝本刀翻面）；
//! 摘要锚 `evidence/summaries/e0328-dota-opening-hud.txt`（勘误版 64/64·
//! sha256 `3620d925f2f91c28287e758b11c26f0a437f5f99f994493364be4a8b2ce4a0df`——
//! **git show HEAD blob 权威面读**，盘面 skip-worktree 陈旧基盲区沿守）。
//! 产品承载＝`game_hud/cine_gate.rs`（四支帧面 journal＋四态首帧发射门）＋
//! `HudRuntime::apply_interface_state_gate`（CinematicPanel 显隐消费）。
//!
//! 显式输入边界（沿留不猜）：帧槽偏移到帧名映射未证＝journal 偏移承载不
//! 映射帧名，产品消费只落 CinematicPanel 唯一已证面；补间体 raw MISSING
//! （U-H3）＝站名沿留；fadein 恢复完成站待核＝过渡态门 Unchanged；引擎
//! 启动默认四态未证＝state 0 门不生效。
//!
//! **极性勘正（2026-12-19 R556 BATTLE-CINEGATEPOL-W 消费落码）**：S3/S4
//! 门决策与端到端断言按 E-0246 批 u SEQ_6f356480 逐站机器读数翻转（e0246
//! 消费注记·批 v 勘正候选③裁定成立）——态 3 隐藏支 `[+0x400] vt+0xd4`＝
//! CinematicPanel 显、态 4 显示支 `vt+0xd0`＝隐；裁定注记落 e0328。
//! 初版 R468 断言（态 3→隐／4→显）已随裁定作废，本件只保留裁定后方。
//!
//! **R561 精化（BATTLE-CINEWIRE-W·E-0328 增补三十七消费）**：S2 显示支
//! 三帧断言随三帧计数承载落位更新（FrameShowTrio→direct 形三站＋`[+0x428]`
//! ·各随 `+0x90=1`/`vt+0x68`）＋帧级 alpha 六站补录；TweenArm 断言随隔站
//! 形载/调站对字段扩展改 `..` 通配（新专套件＝battle_hud_cine_gate_r561）。
//!
//! `--nocapture` 输出 `CINEGATE` 行。

mod common;

use std::path::Path;

use war3::game_hud::cine_gate::{
    gate_first_frame, show_interface_ops, FirstFrameGate, ShowInterfaceOp, FRAME_SLOT_3E4,
    FRAME_SLOT_3EC, FRAME_SLOT_3F0, FRAME_SLOT_3F4, SHOW_INTERFACE_VA,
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

/// 真档会话（先例 game_hud_e0209 同形；语料缺失 panic 不静默绿）。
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

/// S0 摘要锚（HEAD blob 权威面——勘误版探针摘要登记 sha）。
#[test]
fn cine_gate_summary_anchor() {
    let got = sha256_hex("evidence/summaries/e0328-dota-opening-hud.txt");
    assert_eq!(
        got, "3620d925f2f91c28287e758b11c26f0a437f5f99f994493364be4a8b2ce4a0df",
        "摘要 sha 锚"
    );
    eprintln!("CINEGATE S0 summary sha ok");
}

/// S1 隐藏支 journal（flag=0 两 fade 形逐站钉值）。
#[test]
fn cine_gate_hide_ops() {
    assert_eq!(SHOW_INTERFACE_VA, 0x6f35_6480, "ShowInterface 体（EV3）");
    // fade≤0 → hidden：alpha 0＋四帧槽隐藏＋深槽两站＋态 3。
    let ops = show_interface_ops(&CinematicUiState::default(), false, 0.0);
    assert!(ops.contains(&ShowInterfaceOp::ChatBarClearGate), "聊天条门");
    assert!(ops.contains(&ShowInterfaceOp::UserControlFace { flag: false }));
    assert!(ops.contains(&ShowInterfaceOp::MinimapFace {
        write_624: 0,
        write_61c: 1
    }));
    assert!(
        ops.contains(&ShowInterfaceOp::FrameVt {
            slot_off: FRAME_SLOT_3F4,
            vt_off: 0xd0
        }),
        "[+0x3f4] vt+0xd0"
    );
    for &slot in &[FRAME_SLOT_3EC, FRAME_SLOT_3F0, FRAME_SLOT_3E4] {
        assert!(
            ops.contains(&ShowInterfaceOp::FrameByte90Vt {
                slot_off: slot,
                value: 0,
                vt_off: 0x64
            }),
            "[+{slot:#x}] +0x90=0/vt+0x64"
        );
    }
    assert!(ops.contains(&ShowInterfaceOp::StateWrite {
        state: INTERFACE_HIDDEN
    }));
    assert!(ops.contains(&ShowInterfaceOp::AlphaSet { value: 0 }));
    assert!(
        ops.contains(&ShowInterfaceOp::FrameVt {
            slot_off: 0x400,
            vt_off: 0xd4
        }),
        "[+0x400] vt+0xd4"
    );
    assert!(
        ops.contains(&ShowInterfaceOp::FrameByte90Vt {
            slot_off: 0x428,
            value: 0,
            vt_off: 0x64
        }),
        "[+0x428] +0x90=0/vt+0x64"
    );
    // fade>0 → fadeout：态 1＋补间臂（无 alpha/深槽站）。
    let ops2 = show_interface_ops(&CinematicUiState::default(), false, 0.5);
    assert!(ops2.contains(&ShowInterfaceOp::StateWrite {
        state: INTERFACE_FADEOUT
    }));
    assert!(
        ops2.iter().any(|o| matches!(
            o,
            ShowInterfaceOp::TweenArm {
                va: 0x6f32_2670,
                ..
            }
        )),
        "补间臂隔站形载/调站对随增补三十七补录"
    );
    assert!(
        !ops2.contains(&ShowInterfaceOp::AlphaSet { value: 0 }),
        "fadeout 不落 alpha 终值"
    );
    eprintln!("CINEGATE S1 hide ops ok n={} n2={}", ops.len(), ops2.len());
}

/// S2 显示支 journal（flag≠0 两 fade 形）＋入口补间取消前置门。
#[test]
fn cine_gate_show_ops() {
    let ops = show_interface_ops(&CinematicUiState::default(), true, 0.0);
    assert!(ops.contains(&ShowInterfaceOp::UserControlFace { flag: true }));
    assert!(ops.contains(&ShowInterfaceOp::StateWrite {
        state: INTERFACE_SHOWN
    }));
    assert!(ops.contains(&ShowInterfaceOp::AlphaSet { value: 0xff }));
    assert!(ops.contains(&ShowInterfaceOp::MinimapFace {
        write_624: 1,
        write_61c: 1
    }));
    // R561 精化（E-0328 增补三十七 E4 落位）：FrameShowTrio 计数承载→
    // direct 形三站＋[+0x428]，各随 +0x90=1/vt+0x68。
    assert!(
        ops.iter()
            .filter(|o| matches!(
                o,
                ShowInterfaceOp::FrameByte90Vt {
                    value: 1,
                    vt_off: 0x68,
                    ..
                }
            ))
            .count()
            == 4,
        "三帧 direct 形＋[+0x428] vt+0x68"
    );
    assert!(
        ops.contains(&ShowInterfaceOp::FrameAlphaCall {
            slot_off: 0x41c,
            alpha: 0xff,
            force: false
        }),
        "显示支帧级 alpha 站（增补三十七六站）"
    );
    let ops2 = show_interface_ops(&CinematicUiState::default(), true, 0.5);
    assert!(ops2.contains(&ShowInterfaceOp::StateWrite {
        state: INTERFACE_FADEIN
    }));
    assert!(
        ops2.iter().any(|o| matches!(
            o,
            ShowInterfaceOp::TweenArm {
                va: 0x6f32_2330,
                ..
            }
        )),
        "补间臂隔站形载/调站对随增补三十七补录"
    );
    // 入口态∈{1,2} → 前置补间取消。
    let mut mid = CinematicUiState::default();
    mid.interface_state = INTERFACE_FADEOUT;
    assert_eq!(
        show_interface_ops(&mid, true, 0.0)[0],
        ShowInterfaceOp::TweenCancelPreGate
    );
    let mut mid2 = CinematicUiState::default();
    mid2.interface_state = INTERFACE_FADEIN;
    assert_eq!(
        show_interface_ops(&mid2, false, 0.0)[0],
        ShowInterfaceOp::TweenCancelPreGate
    );
    eprintln!("CINEGATE S2 show ops ok");
}

/// S3 四态首帧发射门决策。
#[test]
fn cine_gate_first_frame_decisions() {
    assert_eq!(
        gate_first_frame(0),
        (
            FirstFrameGate::Unset,
            "state unset: engine default unproven"
        )
    );
    assert_eq!(
        gate_first_frame(INTERFACE_FADEOUT).0,
        FirstFrameGate::Unchanged
    );
    assert_eq!(
        gate_first_frame(INTERFACE_FADEIN).0,
        FirstFrameGate::Unchanged
    );
    assert_eq!(gate_first_frame(INTERFACE_HIDDEN).0, FirstFrameGate::Emit);
    assert_eq!(
        gate_first_frame(INTERFACE_SHOWN).0,
        FirstFrameGate::Suppress
    );
    eprintln!("CINEGATE S3 gate decisions ok (R556 polarity flip)");
}

/// S4 产品消费端到端：HudRuntime 门控 CinematicPanel 显隐（E-0177 极性；
/// R556 极性勘正后——hidden→显〔引擎 `vt+0xd4`〕/shown→隐〔`vt+0xd0`〕）。
#[test]
fn cine_gate_hud_runtime_consumes() {
    let mut hud = bound_runtime();
    assert!(!hud.cinematic_panel_visible(), "ctor 隐藏初值（E-0193）");
    // state 0/补间中态 → 不动（先于极性检查，维持 ctor 隐藏形）。
    let mut ui = CinematicUiState::default();
    let (gate4, _) = hud.apply_interface_state_gate(&ui);
    assert_eq!(gate4, FirstFrameGate::Unset);
    assert!(!hud.cinematic_panel_visible(), "未设态维持 ctor 隐藏形");
    ui.interface_state = INTERFACE_FADEIN;
    let (gate3, _) = hud.apply_interface_state_gate(&ui);
    assert_eq!(gate3, FirstFrameGate::Unchanged);
    assert!(!hud.cinematic_panel_visible(), "补间中态维持");
    // state 3=hidden → Emit → 面板显（引擎隐藏支 `[+0x400] vt+0xd4`）。
    ui.interface_state = INTERFACE_HIDDEN;
    let (gate, why) = hud.apply_interface_state_gate(&ui);
    assert_eq!(gate, FirstFrameGate::Emit, "hidden 门");
    assert_eq!(why, "hidden gate (fade<=0, flag=0): panel shown (vt+0xd4)");
    assert!(hud.cinematic_panel_visible(), "面板显翻面");
    // state 4=shown → Suppress → 面板隐（引擎显示支 `vt+0xd0`）。
    ui.interface_state = INTERFACE_SHOWN;
    let (gate2, _) = hud.apply_interface_state_gate(&ui);
    assert_eq!(gate2, FirstFrameGate::Suppress);
    assert!(!hud.cinematic_panel_visible(), "面板隐翻面");
    eprintln!("CINEGATE S4 hud runtime consumes ok (R556 polarity flip)");
}
