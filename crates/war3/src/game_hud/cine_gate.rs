//! HUD 显隐四态发射门（E-0328 增补四③〔ShowInterface `FUN_6f356480` 体级与
//! 显隐写入面〕消费；可写刀②；纯消费零 REA job 零 War3.exe 启动/attach
//! 零运行期探针 零视觉判读）。
//!
//! 消费面＝[`crate::world_runtime::misc_ui_flow::CinematicUiState`]（记录面
//! ——此前全 crates 无 HUD 消费，e0328 增补四③⑥）到 HUD 发射链的门控：
//! ①**四支帧面 journal**（[`show_interface_ops`]＝ShowInterface 体级逐站
//! 承载：入口补间取消前置门＋隐藏/显示两支的聊天条/控制权面/小地图/帧槽/
//! alpha/状态终值）；②**首帧发射门**（[`gate_first_frame`]＝四态决策——
//! state 0=引擎启动默认未证〔EV3 未决〕→门不生效、3=hidden→发射
//! （CinematicPanel 显＝引擎 `vt+0xd4`）、4=shown→抑制（隐＝`vt+0xd0`）、
//! 1/2=补间中态→维持〔完成站待核沿留〕）；③**产品消费**
//! ＝CinematicPanel 显隐面（E-0177 极性·[`HudRuntime::apply_cinematic_visibility`]
//! 既有面）由 [`gate_first_frame`] 驱动。
//!
//! **极性裁定（2026-12-19 R556 BATTLE-CINEGATEPOL-W 落码）**：初版把态
//! 3→抑制（隐）／4→发射（显），与引擎体级方向相反——E-0246 批 u
//! SEQ_6f356480（262 条·probe_e246u_callees_ev.py 三跑同哈希）机器读数＝
//! 隐藏支〔态 3〕对 `[+0x400]` 调 `vt+0xd4`（显·alpha 0xff）／显示支〔态 4〕
//! 调 `vt+0xd0`（隐·alpha 0），e0246 消费注记·批 v 勘正候选③裁定成立，
//! 本件按裁定翻转（裁定注记落 `docs/evidence/e0328.md`；id0x1e 桩 STUB_SEQ
//! 16 条施隐原语同向互证）。
//!
//! **证据边界（沿留不猜）**：`[+0x3f4]/[+0x3ec]/[+0x3f0]/[+0x3e4]/[+0x400]/
//! [+0x428]` 等帧槽到帧名/业务名的映射**未证**（EV3 明令「不得由偏移位置
//! 推断」）——journal 以偏移承载不映射帧名，产品消费只落唯一已证映射的
//! 显隐面（CinematicPanel·E-0193 ctor 隐藏成员）；显示支「三帧 +0x90=1/
//! vt+0x68」偏移未列＝计数承载；补间体 `FUN_6f32e050/6f32e080/6f322670/
//! 6f322330` raw MISSING＝站名沿留（EV3 U-H3）；小地图 fadein 恢复完成站
//! 待核＝过渡态门 Unchanged。

/// `ShowInterface` 体（E-0328 增补四③·E-0231a raw）。
pub const SHOW_INTERFACE_VA: u32 = 0x6f35_6480;
/// `[CGameUI+0x180]` 界面态槽。
pub const INTERFACE_STATE_OFF: u32 = 0x180;
/// `[CGameUI+0x1ac]` 控制权槽（`FUN_6f34ebd0` 写面）。
pub const USER_CONTROL_OFF: u32 = 0x1ac;
/// `[CWorldFrame+0x1c0]=!flag`（经 `[+0x3bc]`）。
pub const WORLD_UC_OFF: u32 = 0x1c0;
/// `[CGameUI+0x1b0]`（`EnableUserUI`；flag=0 支清零）。
pub const USER_UI_OFF: u32 = 0x1b0;
/// `[CGameUI+0x28c]` 字幕偏好（`ForceCinematicSubtitles` 域）。
pub const SUBTITLES_OFF: u32 = 0x28c;
/// 控制权面体（`FUN_6f34ebd0(flag,1,1)`——EV3 两支各一调）。
pub const USER_CONTROL_FACE_VA: u32 = 0x6f34_ebd0;
/// alpha 体（`FUN_6f0b9db0`：隐藏支 0／显示支 0xff）。
pub const ALPHA_VA: u32 = 0x6f0b_9db0;
/// CMinimap 对象槽（`[+0x3c0]`；写 `+0x624`/`+0x61c`）。
pub const MINIMAP_SLOT_OFF: u32 = 0x3c0;
/// 帧槽偏移（EV3 隐藏支在档四槽；**到帧名映射未证＝不推断**）。
pub const FRAME_SLOT_3F4: u32 = 0x3f4;
pub const FRAME_SLOT_3EC: u32 = 0x3ec;
pub const FRAME_SLOT_3F0: u32 = 0x3f0;
pub const FRAME_SLOT_3E4: u32 = 0x3e4;
/// 隐藏支深槽（`[+0x400] vt+0xd4`＋`[+0x428] +0x90=0/vt+0x64`）。
pub const FRAME_SLOT_400: u32 = 0x400;
pub const FRAME_SLOT_428: u32 = 0x428;

use crate::world_runtime::misc_ui_flow::{
    INTERFACE_FADEIN, INTERFACE_FADEOUT, INTERFACE_HIDDEN, INTERFACE_SHOWN,
};
/// 显示支辅助体（fade≤0 支）。
pub const SHOW_SUPPORT_VA: u32 = 0x6f35_4fc0;
/// 显示支前置体（`FUN_6f34e0c0`/`FUN_6f392740`）。
pub const SHOW_PRE_A_VA: u32 = 0x6f34_e0c0;
pub const SHOW_PRE_B_VA: u32 = 0x6f39_2740;
/// 隐藏支清 UI 带体（`FUN_6f378420`——`FUN_6f34ebd0` flag=0 支尾调）。
pub const UI_CLEAR_VA: u32 = 0x6f37_8420;
/// 补间臂体（raw MISSING＝站名沿留·EV3 U-H3）。
pub const TWEEN_HIDE_ARM_VA: u32 = 0x6f32_2670;
pub const TWEEN_SHOW_ARM_VA: u32 = 0x6f32_2330;
pub const TWEEN_CANCEL_A_VA: u32 = 0x6f32_e050;
pub const TWEEN_CANCEL_B_VA: u32 = 0x6f32_e080;

/// `ShowInterface` 体级帧面 op（journal 化·偏移承载不映射帧名）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShowInterfaceOp {
    /// 入口 `[+0x180]∈{1,2}` → 补间取消（`FUN_6f32e050×3/6f32e080`·体沿留）。
    TweenCancelPreGate,
    /// 聊天条门（`[+0x3fc]+0x1dc` 非零 → `FUN_6f392060(0)`；门值运行期域）。
    ChatBarClearGate,
    /// 控制权面 `FUN_6f34ebd0(flag,1,1)`（写 `+0x1ac`/世界 `+0x1c0`；flag=1
    /// 另写世界 `+0x1c4`、flag=0 清 `+0x1b4`＋`FUN_6f378420()`）。
    UserControlFace { flag: bool },
    /// CMinimap 面（`[+0x3c0]` 写 `+0x624`/`+0x61c`）。
    MinimapFace { write_624: i32, write_61c: i32 },
    /// 帧槽虚调（`vt+0xd0` 隐／`vt+0xd4` 清显——E-0177 极性）。
    FrameVt { slot_off: u32, vt_off: u32 },
    /// 帧槽子对象字节＋虚调（`+0x90=0/1` ＋ `vt+0x64` 隐／`vt+0x68` 显）。
    FrameByte90Vt {
        slot_off: u32,
        value: u32,
        vt_off: u32,
    },
    /// 显示支「三帧 +0x90=1/vt+0x68」（偏移未列＝计数承载·沿留）。
    FrameShowTrio { count: u32 },
    /// alpha 面（隐藏 0／显示 0xff）。
    AlphaSet { value: u8 },
    /// 支体站（`FUN_6f09ca50`/`FUN_6f354fc0`/`FUN_6f34e0c0`/`FUN_6f392740`/
    /// `FUN_6f378420`）。
    SupportBody { va: u32 },
    /// `[+0x180]` 终值（1/2/3/4）。
    StateWrite { state: i32 },
    /// 补间臂（fade>0 支；体沿留）。
    TweenArm { va: u32 },
}

/// `ShowInterface(flag, fade)` 四支 journal（EV3 逐站；入口态取 `ui` 现
/// 值——前置补间取消门 `[+0x180]∈{1,2}`）。
pub fn show_interface_ops(
    ui: &crate::world_runtime::misc_ui_flow::CinematicUiState,
    flag: bool,
    fade: f32,
) -> Vec<ShowInterfaceOp> {
    let mut ops = Vec::new();
    if ui.interface_state == INTERFACE_FADEOUT || ui.interface_state == INTERFACE_FADEIN {
        ops.push(ShowInterfaceOp::TweenCancelPreGate);
    }
    if flag {
        // 显示支：前置体＋控制权面(1,1,1)。
        ops.push(ShowInterfaceOp::SupportBody { va: SHOW_PRE_A_VA });
        ops.push(ShowInterfaceOp::UserControlFace { flag: true });
        ops.push(ShowInterfaceOp::SupportBody { va: SHOW_PRE_B_VA });
        if fade > 0.0 {
            // fadein：补间后返回（小地图恢复完成站待核＝沿留）。
            ops.push(ShowInterfaceOp::StateWrite {
                state: INTERFACE_FADEIN,
            });
            ops.push(ShowInterfaceOp::TweenArm {
                va: TWEEN_SHOW_ARM_VA,
            });
        } else {
            // shown：alpha 0xff＋小地图恢复＋三帧显＋辅助体。
            ops.push(ShowInterfaceOp::StateWrite {
                state: INTERFACE_SHOWN,
            });
            ops.push(ShowInterfaceOp::AlphaSet { value: 0xff });
            ops.push(ShowInterfaceOp::MinimapFace {
                write_624: 1,
                write_61c: 1,
            });
            ops.push(ShowInterfaceOp::SupportBody {
                va: SHOW_SUPPORT_VA,
            });
            ops.push(ShowInterfaceOp::FrameShowTrio { count: 3 });
        }
    } else {
        // 隐藏支：聊天条门＋控制权面(0,1,1)＋小地图隐藏＋帧槽隐藏。
        ops.push(ShowInterfaceOp::ChatBarClearGate);
        ops.push(ShowInterfaceOp::UserControlFace { flag: false });
        ops.push(ShowInterfaceOp::MinimapFace {
            write_624: 0,
            write_61c: 1,
        });
        ops.push(ShowInterfaceOp::FrameVt {
            slot_off: FRAME_SLOT_3F4,
            vt_off: 0xd0,
        });
        for &slot in &[FRAME_SLOT_3EC, FRAME_SLOT_3F0, FRAME_SLOT_3E4] {
            ops.push(ShowInterfaceOp::FrameByte90Vt {
                slot_off: slot,
                value: 0,
                vt_off: 0x64,
            });
        }
        if fade > 0.0 {
            ops.push(ShowInterfaceOp::StateWrite {
                state: INTERFACE_FADEOUT,
            });
            ops.push(ShowInterfaceOp::TweenArm {
                va: TWEEN_HIDE_ARM_VA,
            });
        } else {
            ops.push(ShowInterfaceOp::StateWrite {
                state: INTERFACE_HIDDEN,
            });
            ops.push(ShowInterfaceOp::AlphaSet { value: 0 });
            ops.push(ShowInterfaceOp::SupportBody { va: 0x6f09_ca50 });
            ops.push(ShowInterfaceOp::FrameVt {
                slot_off: FRAME_SLOT_400,
                vt_off: 0xd4,
            });
            ops.push(ShowInterfaceOp::FrameByte90Vt {
                slot_off: FRAME_SLOT_428,
                value: 0,
                vt_off: 0x64,
            });
        }
    }
    ops
}

/// 首帧发射门决策。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FirstFrameGate {
    /// 态未设（0）——引擎启动默认显隐未证（EV3 未决）＝门不生效，产品维持
    /// 既有 ctor 隐藏形。
    Unset,
    /// 补间中态（1=fadeout／2=fadein）——完成站待核＝维持当前显隐。
    Unchanged,
    /// 抑制门——HUD 显示态（4·`INTERFACE_SHOWN`）＝CinematicPanel 隐
    /// （引擎显示支 `[+0x400] vt+0xd0`＋alpha 0·E-0177 极性）。
    Suppress,
    /// 发射门——HUD 隐藏态（3·`INTERFACE_HIDDEN`）＝CinematicPanel 显
    /// （引擎隐藏支 `[+0x400] vt+0xd4`＋alpha 0xff）。
    Emit,
}

/// 四态→首帧发射门（EV3 体级语义＋极性裁定 2026-12-19 R556＝E-0246 批 u
/// SEQ_6f356480 逐站机器读数：态 3 隐藏支 `[+0x400] vt+0xd4` 显／态 4 显示
/// 支 `vt+0xd0` 隐——初版映射与引擎方向相反，按 e0246 消费注记·批 v 勘正
/// 候选③裁定翻转。`interface_state`＝[`INTERFACE_STATE_OFF`] 槽值域
/// {0,1,2,3,4}）。返（决策，判据注记）。
pub fn gate_first_frame(interface_state: i32) -> (FirstFrameGate, &'static str) {
    match interface_state {
        0 => (
            FirstFrameGate::Unset,
            "state unset: engine default unproven",
        ),
        INTERFACE_FADEOUT | INTERFACE_FADEIN => (
            FirstFrameGate::Unchanged,
            "tween in flight: completion station unproven",
        ),
        INTERFACE_HIDDEN => (
            FirstFrameGate::Emit,
            "hidden gate (fade<=0, flag=0): panel shown (vt+0xd4)",
        ),
        INTERFACE_SHOWN => (
            FirstFrameGate::Suppress,
            "shown gate (fade<=0, flag!=0): panel hidden (vt+0xd0)",
        ),
        _ => (FirstFrameGate::Unset, "state out of domain"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_runtime::misc_ui_flow::CinematicUiState;

    #[test]
    fn hide_ops_shape() {
        let mut ui = CinematicUiState::default();
        ui.show_interface(false, 0.0); // 先置 hidden 态（3∉{1,2}＝门不触发）。
        let ops = show_interface_ops(&ui, false, 0.0);
        assert_eq!(
            ops[0],
            ShowInterfaceOp::ChatBarClearGate,
            "入口态 3 不命中前置门"
        );
        // 入口态∈{1,2} 才命中前置补间取消。
        let mut mid = CinematicUiState::default();
        mid.interface_state = INTERFACE_FADEOUT;
        let ops_mid = show_interface_ops(&mid, false, 0.0);
        assert_eq!(ops_mid[0], ShowInterfaceOp::TweenCancelPreGate);
        assert!(ops.contains(&ShowInterfaceOp::ChatBarClearGate));
        assert!(ops.contains(&ShowInterfaceOp::UserControlFace { flag: false }));
        assert!(ops.contains(&ShowInterfaceOp::MinimapFace {
            write_624: 0,
            write_61c: 1
        }));
        assert!(ops.contains(&ShowInterfaceOp::FrameVt {
            slot_off: FRAME_SLOT_3F4,
            vt_off: 0xd0
        }));
        assert_eq!(
            ops.iter()
                .filter(|o| matches!(
                    o,
                    ShowInterfaceOp::FrameByte90Vt {
                        value: 0,
                        vt_off: 0x64,
                        ..
                    }
                ))
                .count(),
            3 + 1,
            "三帧＋[+0x428]"
        );
        assert!(ops.contains(&ShowInterfaceOp::StateWrite {
            state: INTERFACE_HIDDEN
        }));
        assert!(ops.contains(&ShowInterfaceOp::AlphaSet { value: 0 }));
        let ops2 = show_interface_ops(&CinematicUiState::default(), false, 0.5);
        assert!(ops2.contains(&ShowInterfaceOp::StateWrite {
            state: INTERFACE_FADEOUT
        }));
        assert!(ops2.contains(&ShowInterfaceOp::TweenArm {
            va: TWEEN_HIDE_ARM_VA
        }));
    }

    #[test]
    fn show_ops_shape() {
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
        assert!(ops.contains(&ShowInterfaceOp::FrameShowTrio { count: 3 }));
        let ops2 = show_interface_ops(&CinematicUiState::default(), true, 0.5);
        assert!(ops2.contains(&ShowInterfaceOp::StateWrite {
            state: INTERFACE_FADEIN
        }));
        assert!(ops2.contains(&ShowInterfaceOp::TweenArm {
            va: TWEEN_SHOW_ARM_VA
        }));
        // 入口补间取消门：现态 fadeout 时再调 → 前置取消。
        let mut mid = CinematicUiState::default();
        mid.interface_state = INTERFACE_FADEOUT;
        assert_eq!(
            show_interface_ops(&mid, false, 0.0)[0],
            ShowInterfaceOp::TweenCancelPreGate
        );
    }

    #[test]
    fn gate_shape() {
        assert_eq!(
            gate_first_frame(0),
            (
                FirstFrameGate::Unset,
                "state unset: engine default unproven"
            )
        );
        assert_eq!(gate_first_frame(1).0, FirstFrameGate::Unchanged);
        assert_eq!(gate_first_frame(2).0, FirstFrameGate::Unchanged);
        assert_eq!(gate_first_frame(3).0, FirstFrameGate::Emit);
        assert_eq!(gate_first_frame(4).0, FirstFrameGate::Suppress);
    }
}
