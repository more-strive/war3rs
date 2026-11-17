//! 主链输入环（`input_ring`）——帧间输入采集 → 逐帧 drain →
//! [`crate::frame_driver::FrameInput`] 供给面（2026-11-16 主链输入环班，
//! 纯消费零新取证）：窗口宿主在两帧之间累积事件，帧构造时一次排空喂给
//! [`crate::frame_driver::FrameDriver`]（步①输入采集既有链零改动）。
//!
//! # 证据链（纯消费）
//!
//! - **E-0174 D7**：引擎输入回调逐消息表——归一化单一源=
//!   [`crate::game_input::source`]（`NormalizedInput` 全表/`winit_key`/
//!   `from_normalized`→`SourcedInput` 去向注记），本模块零复制零新语义；
//! - E-0094④（press→release→click 激活链——环排空经总线复现暂停命令对）；
//! - E-0117④（修饰键=**消费期活读**非事件流——环内无 ModifierProbe 事件位，
//!   读数经宿主另行供给，本环不镜像）；
//! - E-0213 面③（CameraPanTick 输入起源未证〔未决①〕——平移不入环，
//!   恒宿主显式输入承载）；
//! - E-0231 刀13（`FrameInput` 供给面=本环下游）。
//!
//! # 边界（勿越）
//!
//! 1. **零新事件语义**：本环只做收集/排序/排空；VK 转写/消息归一化/去向
//!    注记单一源=`game_input::source`。winit 非键盘事件→`NormalizedInput`
//!    的构造=宿主域（变体即结构体，宿主自构造）——本环不造 winit 鼠标
//!    适配面（不猜掩码位语义）。
//! 2. **不镜像引擎环**：`window::pump::RingLog16`=wndproc 诊断环形日志
//!    （320B 带），非输入队列；本环=宿主侧帧间采集，**无容量/覆盖语义
//!    可宣称**（到达序=发生序 FIFO，无界）。
//! 3. 鼠标/字符/IME/焦点族经 `from_normalized` → `InputEvent::Unknown`
//!    结构化去向注记（「无会话命令面在证」）——零伪造命令。
//! 4. 门读数（`ActivateGate`/`SendGateReadings`）=帧时读数，drain 时显式
//!    供给（与既有 `SourcedInput::from_normalized`/总线 `feed` 同口径）。

use crate::frame_driver::{FrameInput, OutboxFlushSpec};
use crate::game_input::source::{
    winit_key, InputOrigin, NormalizedInput, SourcedInput, WinitKeyInput,
};
use crate::glue::evtrt::ActivateGate;
use crate::netcmd::SendGateReadings;

/// 一条采集记录（到达序=发生序；来源随行）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RingEntry {
    pub origin: InputOrigin,
    pub normalized: NormalizedInput,
}

/// 帧间输入采集环（宿主侧收集面；见模块头边界 2——无容量语义）。
#[derive(Debug, Default)]
pub struct InputRing {
    entries: Vec<RingEntry>,
}

impl InputRing {
    pub fn new() -> Self {
        Self::default()
    }

    /// 采集一条归一化输入（任意来源；winit 非键盘事件的 NormalizedInput
    /// 构造=宿主域，见边界 1）。
    pub fn push(&mut self, origin: InputOrigin, normalized: NormalizedInput) {
        self.entries.push(RingEntry { origin, normalized });
    }

    /// 采集 winit 键事件（薄包装 [`winit_key`]，origin=Winit；VK 域=
    /// 宿主转写，不反推引擎）。
    pub fn push_winit_key(&mut self, input: WinitKeyInput) {
        self.push(InputOrigin::Winit, winit_key(input));
    }

    /// winit 宿主鼠标键事件入环（E-0174 沿留「winit 鼠标适配」收口：
    /// `host_mouse_button` 掩码门单一源——消息族/掩码位/X 键 HIWORD 口径
    /// 全在该构造器，本包装零重复）。
    pub fn push_winit_mouse(
        &mut self,
        button: crate::game_input::source::HostMouseButton,
        pressed: bool,
        x: i32,
        y: i32,
    ) {
        self.push(
            InputOrigin::Winit,
            crate::game_input::source::host_mouse_button(button, pressed, x, y),
        );
    }

    /// 待排空条目数（审计面）。
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// 环空。
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 待排空只读视图（到达序；审计面，不消费）。
    pub fn pending(&self) -> &[RingEntry] {
        &self.entries
    }

    /// 排空为原始采集条目（到达序；**保留 `NormalizedInput` 变体面**——
    /// 供需要逐族细分的消费者，如 [`crate::game_input::route`] 的四去向
    /// 路由；[`Self::drain`] 即在本面之上折叠）。
    pub fn drain_entries(&mut self) -> Vec<RingEntry> {
        self.entries.drain(..).collect()
    }

    /// 排空为来源化输入序列（逐条 [`SourcedInput::from_normalized`]：
    /// 键盘族→真事件；其余族→`InputEvent::Unknown` 结构化去向注记）。
    /// `gate`=帧时激活门读数（单一读数供整批=帧级快照口径）。
    ///
    /// 折叠单一源=`drain_entries` + `from_normalized`（不另写序）。
    pub fn drain(&mut self, gate: ActivateGate) -> Vec<SourcedInput> {
        self.drain_entries()
            .into_iter()
            .map(|e| SourcedInput::from_normalized(e.origin, e.normalized, gate))
            .collect()
    }

    /// 排空并装配整帧输入（环+门读数+发送读数+出站装配参数一步到位；
    /// `FrameInput` 字段面零改动——纯组合便利面）。
    pub fn drain_frame(
        &mut self,
        ts_ms: i32,
        gate: ActivateGate,
        send_readings: SendGateReadings,
        outbox_flush: Option<OutboxFlushSpec>,
    ) -> FrameInput {
        let inputs = self.drain(gate);
        FrameInput {
            ts_ms,
            inputs,
            send_readings,
            outbox_flush,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_input::{KeyKind, ACTIVATE_GATE_OPEN};

    #[test]
    fn winit_key_push_drain_roundtrip() {
        let mut ring = InputRing::new();
        ring.push_winit_key(WinitKeyInput {
            vk: 0x20,
            repeat: false,
            pressed: true,
        });
        ring.push_winit_key(WinitKeyInput {
            vk: 0x20,
            repeat: false,
            pressed: false,
        });
        assert_eq!(ring.len(), 2);
        let drained = ring.drain(ACTIVATE_GATE_OPEN);
        assert!(ring.is_empty(), "排空=逐帧消费语义");
        // 键盘族→真事件（InputEvent::Key 携带 kind）。
        assert!(matches!(
            drained[0].event,
            crate::game_input::InputEvent::Key {
                kind: KeyKind::Press,
                vk: 0x20,
                ..
            }
        ));
        assert!(matches!(
            drained[1].event,
            crate::game_input::InputEvent::Key {
                kind: KeyKind::Release,
                vk: 0x20,
                ..
            }
        ));
        assert_eq!(drained[0].origin, InputOrigin::Winit);
    }

    #[test]
    fn drain_frame_assembles_frame_input() {
        let mut ring = InputRing::new();
        ring.push_winit_key(WinitKeyInput {
            vk: 0x0d,
            repeat: false,
            pressed: true,
        });
        let frame = ring.drain_frame(
            125,
            ACTIVATE_GATE_OPEN,
            SendGateReadings::OPEN,
            Some(OutboxFlushSpec {
                frame: 0x1e,
                sender_key: 0,
                sender: 1,
                pump_flag: true,
            }),
        );
        assert_eq!(frame.ts_ms, 125);
        assert_eq!(frame.inputs.len(), 1);
        assert_eq!(frame.outbox_flush.map(|s| s.frame), Some(0x1e));
        assert!(ring.is_empty());
    }
}
