//! 世界帧 hover 状态承载与三模式对称注册注销（E-0313 增补 INPUT-FHDRV-EV2
//! §B/§E，落码契约 **C-EV2-2**/**C-EV2-3** 帧宿主面；2026-12-09
//! INPUT-FHDRV-W 纯消费写码窗——纯核单一源=game_input，本面零复制零放宽）。
//!
//! # 证据锚（全部在库，零重复取证）
//!
//! - **hover 状态域**（e0313j §5；INPUT-W5 已落纯核）：`[wf+0x244]` 当前
//!   悬停实体＋`[wf+0x1c4]` 静默清旧门——纯核单一源=
//!   [`crate::game_input::world_pick::HoverTrackState`]／
//!   [`crate::game_input::world_pick::world_pick_hover_step`]／
//!   [`crate::game_input::world_pick::world_hover_clear`]。
//! - **三模式对称注册**（e0313j §2）：CGameUI ctor 0x6f349fa0（@0x6f34b6af/ca）
//!   初始为 CSelectMode 注册 0x1a0066/0x1a0067 再调 FUN_6f356ac0 激活；
//!   CSelectMode slot9=0x6f372590（`[wf+0x1c0]` 门→零支 FUN_6f36c240 清旧→
//!   wf->vt+8 注册→尾部 FUN_6f36f210 重拾取 @0x6f372611）/slot10=0x6f373400
//!   注销；CTargetMode slot9=0x6f38c070（兼置 `[wf+0x1c4]=1` @0x6f38c4a3/bf）/
//!   slot10=0x6f390c40；CBuildMode 0x6f3c33e0/0x6f3c2a90。spec 表单一源=
//!   [`crate::game_input::modes::HOVER_MODE_REGISTRATIONS`]；生命周期纯核=
//!   [`crate::game_input::modes::HoverModeLifecycle`]。
//! - **发射序**（e0313j §2）：FUN_6f36ec40 变更时先离场（`[ev+0x34]=0`）后
//!   入场（`[ev+0x34]=1`）；FUN_6f36c240 清当前 hover 并发离场 0x1a0066——
//!   两序都由纯核保证，本面只落档。
//! - **发送方/接收方锚**：`CTrackable::OnTrack`（FUN_6f210b30）唯二 E8 站
//!   （0x6f36f0f4 发送侧／0x6f222712 `CTrackable::slot3` 接收侧，vt
//!   0x6f971318[3] 遇 0x1a006a 分派）。
//!
//! # 边界（未证不实现）
//!
//! - 六枚模式 hover 消费体（0x6f3775c0/0x6f375a60/0x6f3a5e40/0x6f3a1620/
//!   0x6f3c3210/0x6f3c2e80）内部高亮/提示行为＝沿留（INPUT-FHDRV-EV2 §H.1，
//!   INPUT-W5 同沿留）——本面投递日志只记「tag→handler 锚」，不模拟效果。
//! - `[wf+0x1c4]` 在三个已落模型各有一份承载（worldframe.rs 的 slot10 门
//!   f1c4／HoverTrackState.gate_f1c4／HoverModeLifecycle.wf_f1c4）——同一
//!   引擎字段的分立投影；本面接线前两者（后者保持 game_input 面不动）。
//! - FUN_6f369810/FUN_6f36d230（`[wf+0x1c0]` 门两支体）未逐句＝只按
//!   HoverModeLifecycle.cleared_hover_on_zero_f1c0 布尔面落档。

use super::*;

/// 一次 hover 域事件日志（链级投影=`hover_journal`）。
#[derive(Debug, Clone, PartialEq)]
pub enum HoverJournalEvent {
    /// 一次 hover 步进（`world_pick_hover_step` 纯核结果；emits 逐条后记）。
    PickStep { ret: u32, changed: bool },
    /// 一条 hover 事件发射（先离场后入场序=纯核保证）。
    Emitted(crate::game_input::world_pick::HoverEmit),
    /// 投递到注册面（tag→handler 锚；消费体内部＝沿留不模拟）。
    Delivered { tag: u32, handler: u32 },
    /// 模式注册面变化（对称对 0x1a0066/0x1a0067；activate=false=注销）。
    ModeRegistered { mode: &'static str, activate: bool },
    /// CTargetMode 激活兼置 `[wf+0x1c4]=1`（同址投影到 hover 静默门）。
    SilentGateSet,
    /// CSelectMode 激活尾部重拾取请求（FUN_6f36f210 @0x6f372611）。
    RepickRequested,
    /// FUN_6f36c240 清旧 hover（`[wf+0x1c0]` 门零支尾段）。
    HoverCleared,
}

/// 世界帧 hover 域链级承载：`[wf+0x240/0x244]` 悬停实体＋`[wf+0x1c4]` 门
/// （纯核=game_input::world_pick 单一源）＋当前模式注册生命周期（纯核=
/// game_input::modes 单一源）＋本面日志。
#[derive(Debug, Default)]
pub struct WorldFrameHoverState {
    /// hover 纯核状态（悬停实体＋静默门）。
    hover: crate::game_input::world_pick::HoverTrackState,
    /// 当前模式 hover 注册生命周期。
    lifecycle: crate::game_input::modes::HoverModeLifecycle,
    /// 当前注册模式（`HOVER_MODE_REGISTRATIONS` 位；None=未注册）。
    active_mode: Option<usize>,
    /// 本面日志（追加式；显式输入驱动）。
    journal: Vec<HoverJournalEvent>,
}

impl WorldFrameHoverState {
    /// hover 步进（C-EV2-2 纯核包装）：`world_pick_hover_step` 单一源调用；
    /// 发射逐条落档并按当前注册面投递（0x1a0066/0x1a0067→模式 slot3 跳表
    /// handler 锚；0x1a006a→`CTrackable::slot3` 0x6f2226f0 接收锚）。
    pub fn pick_step(
        &mut self,
        input: crate::game_input::world_pick::WorldPickInput,
        trackable_subscribed_80208: bool,
    ) -> crate::game_input::world_pick::WorldPickOutcome {
        use crate::game_input::modes::HOVER_MODE_REGISTRATIONS;
        use crate::game_input::world_pick::track_events as te;
        use crate::game_input::world_pick::HoverEmit;
        let outcome = crate::game_input::world_pick::world_pick_hover_step(
            &mut self.hover,
            input,
            trackable_subscribed_80208,
        );
        self.journal.push(HoverJournalEvent::PickStep {
            ret: outcome.ret,
            changed: outcome.changed,
        });
        for emit in &outcome.emits {
            self.journal.push(HoverJournalEvent::Emitted(*emit));
            // 投递锚（handler=当前注册模式 slot3 跳表项；未注册面零投递）。
            match emit {
                HoverEmit::WorldFrameFire { tag, .. } => {
                    if let Some(mi) = self.active_mode {
                        let spec = &HOVER_MODE_REGISTRATIONS[mi];
                        let handler = if *tag == te::TAG_GHOST_SPRITE_TRACK {
                            spec.handler_ghost_track
                        } else {
                            spec.handler_sprite_track
                        };
                        self.journal
                            .push(HoverJournalEvent::Delivered { tag: *tag, handler });
                    }
                }
                HoverEmit::TrackableOnTrack { tag, .. } => {
                    // CTrackable::slot3 接收侧（FUN_6f2226f0，站 0x6f222712）。
                    self.journal.push(HoverJournalEvent::Delivered {
                        tag: *tag,
                        handler: te::VT_CTRACKABLE,
                    });
                }
            }
        }
        outcome
    }

    /// FUN_6f36c240 清旧 hover 纯核包装（清当前 hover 并发离场 0x1a0066）。
    pub fn hover_clear(&mut self) -> Option<crate::game_input::world_pick::HoverEmit> {
        let emitted = crate::game_input::world_pick::world_hover_clear(&mut self.hover);
        self.journal.push(HoverJournalEvent::HoverCleared);
        if let Some(emit) = &emitted {
            self.journal.push(HoverJournalEvent::Emitted(*emit));
        }
        emitted
    }

    /// 模式激活（C-EV2-3 对称注册面包装）：`HoverModeLifecycle::activate`
    /// 纯核调用＋注册日志＋同址投影接线（CTargetMode 兼置 `[wf+0x1c4]=1`
    /// →hover 静默门；CSelectMode 清旧支→hover_clear；尾部重拾取→日志）。
    /// `spec_index`=`HOVER_MODE_REGISTRATIONS` 位。
    pub fn mode_activate(&mut self, spec_index: usize, wf_f1c0: u32) {
        use crate::game_input::modes::HOVER_MODE_REGISTRATIONS;
        let spec = &HOVER_MODE_REGISTRATIONS[spec_index];
        self.lifecycle.activate(spec, wf_f1c0);
        self.active_mode = Some(spec_index);
        self.journal.push(HoverJournalEvent::ModeRegistered {
            mode: spec.mode_name,
            activate: true,
        });
        if self.lifecycle.cleared_hover_on_zero_f1c0 {
            self.hover_clear();
        }
        if self.lifecycle.wf_f1c4 {
            // [wf+0x1c4] 同一引擎字段的第二投影（CTargetMode slot9 站
            // 0x6f38c4a3/bf）。
            self.hover.gate_f1c4 = true;
            self.journal.push(HoverJournalEvent::SilentGateSet);
        }
        if self.lifecycle.repick_requested {
            self.journal.push(HoverJournalEvent::RepickRequested);
        }
    }

    /// 模式退栈/注销（对称面；`HoverModeLifecycle::deactivate` 纯核调用）。
    pub fn mode_deactivate(&mut self, spec_index: usize) {
        use crate::game_input::modes::HOVER_MODE_REGISTRATIONS;
        let spec = &HOVER_MODE_REGISTRATIONS[spec_index];
        self.lifecycle.deactivate(spec);
        self.active_mode = None;
        self.journal.push(HoverJournalEvent::ModeRegistered {
            mode: spec.mode_name,
            activate: false,
        });
    }

    /// 本面日志（只读投影）。
    pub fn journal(&self) -> &[HoverJournalEvent] {
        &self.journal
    }

    /// 当前注册模式（`HOVER_MODE_REGISTRATIONS` 位；None=未注册）。
    pub fn active_mode(&self) -> Option<usize> {
        self.active_mode
    }
}

impl WorldEntryChain {
    /// hover 状态显式输入面（步进/清旧/模式激活注销）。
    pub fn hover_state(&mut self) -> &mut WorldFrameHoverState {
        &mut self.hover
    }

    /// hover 域日志投影（追加式）。
    pub fn hover_journal(&self) -> &[HoverJournalEvent] {
        self.hover.journal()
    }

    /// CGameUI ctor 初始注册（0x6f349fa0 @0x6f34b6af/ca 站转录＝显式装配
    /// 动作）：为 CSelectMode 注册 0x1a0066/0x1a0067（`wf_f1c0`=ctor 期
    /// `[wf+0x1c0]` 读数，门支由纯核面承载；再调 FUN_6f356ac0 激活＝引擎
    /// 侧后续站，本面不造）。
    pub fn hover_install_default_select_mode(&mut self, wf_f1c0: u32) {
        // HOVER_MODE_REGISTRATIONS[0] = CSelectMode。
        self.hover.mode_activate(0, wf_f1c0);
    }
}
