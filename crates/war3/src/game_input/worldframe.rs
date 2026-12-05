//! 世界帧输入态机（E-0335 Q3 slot9/10/11/12＋门翻转体 0x6f34ebd0 消费；纯核
//! 状态机——域偏移按 raw 写站承载，宿主读数显式供给）。
//!
//! # 证据链（E-0335 Q3；锚常量单一源=[`super::layout_anchors`]）
//!
//! - **slot10=FUN_6f3683f0**（逐鼠标事件世界拾取）：`[事件+0x24/0x28]` 坐标→
//!   FUN_6f0bd460 rect（E-0244 事实⑤ 同体）→**拾取门 `[wf+0x1c4]≠0 ∨
//!   [wf+0x390]≥0.12`**→FUN_6f36ec40；调用方=帧树递归分发 0x6f0996e0。
//! - **slot11=FUN_6f368480**（鼠标状态更新）：**节流累积复位 `[wf+0x390]+=
//!   [wf+0x23c]`、`[wf+0x23c]=0`**＋FUN_6f35ebe0/0x6f30d610/0x6f186d60（时间
//!   槽对，E-0332 S5.1/5.2 同款）＋经 `[wf+0x19c]→[+0x34]`＝本机玩家
//!   CSelectionWar3 刷 UI（选容器 UI 刷新边）。
//! - **slot9=0x6f099210**（帧基「鼠标状态更新」序列）：连调 `[vt+0x2c]`→
//!   `[vt+0x30]`→`[vt+0x34]`（slot11→slot12→slot13）。
//! - **门翻转体 0x6f34ebd0**（E-0328 Enable*Select 三旗邻体，ret 0xc）两向写：
//!   `arg0≠0→[wf+0x1c0]=0＋FUN_6f36c240＋[wf+0x1c4]=1`（开）；
//!   `arg0==0→FUN_6f36c240＋[wf+0x1b4] 非零则 call [eax+0x28]（取消框选形）
//!   ＋[wf+0x1c0]=1＋[CGameUI+0x1ac]=0`（关）。
//!
//! # 边界（未证不实现）
//!
//! - `[wf+0x1c0]`/`[wf+0x1c4]`/`[CGameUI+0x1ac]` 的业务语义未证（域偏移按
//!   raw 写站承载；开向写 c4=1、关向**不写 c4**——raw 只证两向已列写站）。
//! - slot10 的 FUN_6f36ec40 拾取下游与 slot12 的 21 光标形状逐形语义不在
//!   本刀（形状 kind 清单在 E-0335 文本、消费面未闭）——只落门与序列。
//! - 取消框选调用 `[eax+0x28]`＝slot10（E-0328 取消框选槽，模式族 vt[10] 同
//!   槽位域）——对象与模式链接线未闭，记录为布尔边不建模调用。

use super::layout_anchors::wf_slots;

/// 节流门限（[wf+0x390]≥0.12 秒；slot10 拾取门第二支）。
pub const THROTTLE_GATE_SECS: f32 = 0.12;

/// 世界帧输入域状态（被追踪域的显式承载面——读数/写入全经本结构，不冒充
/// 引擎实例；各域语义注记见模块头边界）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WorldFrameInputState {
    /// `[wf+0x1c0]`（门翻转体两向写站域；业务语义未证，按域承载）。
    pub f1c0: u32,
    /// `[wf+0x1c4]`（slot10 拾取门标志；开向写 1）。
    pub f1c4: u32,
    /// `[wf+0x1b4]`（关向取消框选对象域；非零→取消框选调用边）。
    pub f1b4: u32,
    /// `[wf+0x19c]`（slot11 刷 UI 边的选容器指针域——本机玩家 CSelectionWar3）。
    pub f19c: u32,
    /// `[wf+0x23c]`（节流步进累加域）。
    pub throttle_step: f32,
    /// `[wf+0x390]`（节流累积域；slot10 第二支门限读数）。
    pub throttle_acc: f32,
    /// `[CGameUI+0x1ac]`（关向写 0；业务语义未证）。
    pub cgameui_f1ac: u32,
}

/// slot10 拾取门（FUN_6f3683f0 门段）：`[wf+0x1c4]≠0 ∨ [wf+0x390]≥0.12`。
pub fn world_pickup_gate(s: &WorldFrameInputState) -> bool {
    s.f1c4 != 0 || s.throttle_acc >= THROTTLE_GATE_SECS
}

/// slot11 节流累积复位（FUN_6f368480 门段）：`acc += step; step = 0`；
/// 返回复位后累积值。
pub fn throttle_reset(s: &mut WorldFrameInputState) -> f32 {
    s.throttle_acc += s.throttle_step;
    s.throttle_step = 0.0;
    s.throttle_acc
}

/// slot11 选容器 UI 刷新边读数（FUN_6f368480：经 `[wf+0x19c]→[+0x34]`）——
/// 非空即有本机玩家 CSelectionWar3 刷 UI 边（对象/接线域未闭，布尔承载）。
pub fn selection_ui_refresh_pending(s: &WorldFrameInputState) -> bool {
    s.f19c != 0
}

/// slot9 连调序（帧基 0x6f099210：`[vt+0x2c]→[vt+0x30]→[vt+0x34]`＝
/// slot11→slot12→slot13）。
pub const SLOT9_CALL_SEQ: [u32; 3] = [0x2c, 0x30, 0x34];

/// 门翻转方向（arg0 两向）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateFlip {
    /// `arg0≠0`＝开。
    Enable,
    /// `arg0==0`＝关。
    Disable,
}

/// 门翻转执行记录（两向已证写站的逐站账；审计面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GateFlipRecord {
    /// helper FUN_6f36c240 调用（两向皆调）。
    pub helper_called: bool,
    /// `[wf+0x1c0]` 写值（两向各写：开=0 / 关=1）。
    pub f1c0_write: Option<u32>,
    /// `[wf+0x1c4]` 写值（仅开向写 1；关向 raw 无写站=不写）。
    pub f1c4_write: Option<u32>,
    /// 取消框选调用边（仅关向：`[wf+0x1b4]≠0 → call [eax+0x28]`）。
    pub cancel_boxselect_called: bool,
    /// `[CGameUI+0x1ac]` 写值（仅关向写 0）。
    pub cgameui_f1ac_write: Option<u32>,
}

/// 门翻转体 0x6f34ebd0 两向写（E-0328 Enable*Select 邻体逐句转录）。
pub fn gate_flip(s: &mut WorldFrameInputState, dir: GateFlip) -> GateFlipRecord {
    match dir {
        GateFlip::Enable => {
            s.f1c0 = 0;
            s.f1c4 = 1;
            GateFlipRecord {
                helper_called: true,
                f1c0_write: Some(0),
                f1c4_write: Some(1),
                cancel_boxselect_called: false,
                cgameui_f1ac_write: None,
            }
        }
        GateFlip::Disable => {
            let cancel = s.f1b4 != 0;
            s.f1c0 = 1;
            s.cgameui_f1ac = 0;
            GateFlipRecord {
                helper_called: true,
                f1c0_write: Some(1),
                f1c4_write: None,
                cancel_boxselect_called: cancel,
                cgameui_f1ac_write: Some(0),
            }
        }
    }
}

/// 门翻转体 VA（引 [`wf_slots::FN_GATE_FLIP`] 单一源——本模块零复制）。
pub const FN_GATE_FLIP: u32 = wf_slots::FN_GATE_FLIP;

#[cfg(test)]
mod tests {
    use super::*;

    /// slot10 拾取门两支（[wf+0x1c4]≠0 ∨ acc≥0.12）。
    #[test]
    fn pickup_gate_two_arms() {
        let mut s = WorldFrameInputState::default();
        assert!(!world_pickup_gate(&s), "两支皆空");
        s.throttle_acc = 0.11;
        assert!(!world_pickup_gate(&s), "累积未达门限");
        s.throttle_acc = THROTTLE_GATE_SECS;
        assert!(world_pickup_gate(&s), "累积达 0.12");
        s.throttle_acc = 0.0;
        s.f1c4 = 1;
        assert!(world_pickup_gate(&s), "c4 标志支");
    }

    /// slot11 节流累积复位（acc+=step; step=0）与刷 UI 边。
    #[test]
    fn throttle_accum_reset() {
        let mut s = WorldFrameInputState {
            throttle_acc: 0.05,
            throttle_step: 0.08,
            f19c: 7,
            ..Default::default()
        };
        assert_eq!(throttle_reset(&mut s), 0.13);
        assert_eq!(s.throttle_step, 0.0);
        assert_eq!(s.throttle_acc, 0.13);
        assert!(selection_ui_refresh_pending(&s));
        s.f19c = 0;
        assert!(!selection_ui_refresh_pending(&s));
        // 复位后门限对拍：0.05+0.08=0.13≥0.12 → 门开（与 54 断言摘要
        // 「0.12s 节流门」口径一致）。
        assert!(world_pickup_gate(&s));
    }

    /// 门翻转两向写站（开={c0=0,c4=1}；关={helper,取消边,c0=1,1ac=0}）。
    #[test]
    fn gate_flip_two_direction_writes() {
        let mut s = WorldFrameInputState {
            f1b4: 9,
            ..Default::default()
        };
        let rec = gate_flip(&mut s, GateFlip::Enable);
        assert_eq!(rec.f1c0_write, Some(0));
        assert_eq!(rec.f1c4_write, Some(1));
        assert!(!rec.cancel_boxselect_called);
        assert_eq!(s.f1c0, 0);
        assert_eq!(s.f1c4, 1);
        let rec2 = gate_flip(&mut s, GateFlip::Disable);
        assert_eq!(rec2.f1c0_write, Some(1));
        assert_eq!(rec2.f1c4_write, None, "关向无 c4 写站（raw 只证两向已列）");
        assert!(rec2.cancel_boxselect_called, "f1b4≠0 → 取消框选边");
        assert_eq!(rec2.cgameui_f1ac_write, Some(0));
        assert_eq!(s.f1c0, 1);
        assert_eq!(s.cgameui_f1ac, 0);
        // f1b4 空→无取消边。
        s.f1b4 = 0;
        let rec3 = gate_flip(&mut s, GateFlip::Disable);
        assert!(!rec3.cancel_boxselect_called);
    }

    /// slot9 连调序与锚单一源（vt 偏移序=slot11→12→13）。
    #[test]
    fn slot9_sequence_and_anchors() {
        assert_eq!(SLOT9_CALL_SEQ, [0x2c, 0x30, 0x34]);
        assert_eq!(FN_GATE_FLIP, wf_slots::FN_GATE_FLIP);
        assert_eq!(FN_GATE_FLIP, 0x6f34_ebd0);
        // slot 序与 vt 偏移换算对合（slot n=vt+4n）。
        assert_eq!(wf_slots::SLOT10_WORLD_PICKUP, 0x6f36_83f0);
        assert_eq!(wf_slots::SLOT11_STATE_UPDATE, 0x6f36_8480);
    }
}
