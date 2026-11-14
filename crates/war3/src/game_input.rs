//! 输入事件 → 会话命令泵（消费刀·持续循环班：把输入事件接入
//! [`GameSession::submit`] 命令面）。
//!
//! 证据（全部在库，零新取证；证据契约表=[`INPUT_CONTRACT`]）：
//! - **E-0094**（线四键盘激活链：分发器激活门=flags 0x40 位拦 + 跳表
//!   type∈{6,10,0x10,0x14} 激活路 → 槽7 → **press→release→click** 顺序
//!   组合〔`ctrlrt::key_activate`〕→ fire → 屏槽3 case 分发；键面只收
//!   已证 TAB/RETURN/SPACE/ESC——`evtrt::key_face` 归类，不在库不造）；
//! - **E-0101**（fire 起源链：fire 入口=控件槽4 守卫 → 桶走查
//!   `FUN_6f056340` → 观察者槽3（载荷=槽55 注册事件号）；事实⑥ 鼠标
//!   路径反证——鼠标点击不走 hwnd 解析器，**本泵不建鼠标坐标面**）；
//! - **E-0210**（命令域：子码 0x01=Pause/0x02=Unpause ∈ 70 码全表；命令码
//!   =`0x000a0000|子码`；泵 case 表/实时门 {0x01,0x02,0x06} 惰门
//!   （`[env+0x2a8]` 封锁许可位，`RealtimeAdmit::WhenIdle`））；
//! - **E-0213**（面②暂停命令对：切换钮 `FUN_6f3a53b0` **`CMP [this+0x170],0`
//!   翻转二选一汇编定案**——0→栈构 Pause{+8=0xa0001,+0x14=1}调
//!   `FUN_6f27df60` / 非 0→栈构 Unpause{+8=0xa0002,+0x14=2}调
//!   `FUN_6f3496b0`；发送门/预算/构造形状全在 [`crate::camstate`] 刀3/19；
//!   面③平移 tick 链与面四三门链冻结锚=[`Family::CameraPanTick`] 节）；
//! - 相邻在库（引用不重复取证）：**E-0167⑤/⑥**（对局内 EscMenu 三 Panel
//!   case 表+MainPanel `0x40060064` 支=`FUN_6f3a1d30` ESC(0x200)/0x309
//!   状态机分流；ESC 三段接线=帧族键通道域）与 **E-0192**（MainPanel
//!   case0 `PauseButton` → `FUN_6f3a53b0`）经 [`crate::glue::cases`]
//!   `ESC_MAIN_CASES`/`ESC_ROUTE_BY_STATE` 单一源消费。
//!
//! 输入面边界（勿越）：
//! 1. 宿主/OS 读数（激活门 flags/type、+0x170 面板态、平移使能门等）一律
//!    **显式输入承载**（沿 `evtrt` 惯例），不冒充宿主读数；
//! 2. 鼠标坐标→命令面不建（E-0101⑥ 反证；任务禁猜鼠标坐标转换）；
//! 3. 单位选择/路径寻路（UnitOrder* 族 0x10-0x1e）不在本刀——输入起源
//!    未闭合（任务禁猜），不实现；
//! 4. 无会话命令面的输入（ESC/取消=对局内 UI 域操作）**不进 submit**，
//!    结构化记录去向+注记（[`InputReject::NoSessionCommand`]）。

use crate::camstate::{self, pause_vtables};
use crate::game_session::{CommandResult, GameSession, SessionCommand};
use crate::glue::evtrt::{key_face, ActivateGate, KeyFace};
use crate::netcmd::{self, RealtimeAdmit};
use crate::window::pump::{is_activate_type, targets::OBJ_FLAGS_NO_ACTIVATE};

// ===== 输入面 =====

/// 键事件三态（OS 键面：自动重复=按住期重复 KEYDOWN，无 KEYUP）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyKind {
    Press,
    Release,
    Repeat,
}

/// 输入事件（headless 显式输入面）。
#[derive(Debug, Clone, Copy)]
pub enum InputEvent {
    /// 键盘事件（`vk`=虚拟键值；键面经 `evtrt::key_face` 归类——只收已证
    /// 键面。`gate`=聚焦控件激活门读数，调用方供给）。
    Key {
        vk: u32,
        kind: KeyKind,
        gate: ActivateGate,
    },
    /// 未在库输入族（不造面——显式登记拒绝）。
    Unknown(&'static str),
}

// ===== 记录面（结构化命令记录与拒绝原因） =====

/// 命令族（记录分类面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    /// 暂停/恢复切换（MainPanel case0 PauseButton → `FUN_6f3a53b0`）。
    PauseToggle,
    /// 未在库输入。
    UnknownInput,
}

/// 切换方向（`FUN_6f3a53b0`：`CMP [this+0x170],0`——0→Pause / 非 0→Unpause）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToggleDirection {
    /// 暂停支（栈构 `{+8=0xa0001, +0x14=1}` → 发送核 `FUN_6f27df60`）。
    Pause,
    /// 恢复支（栈构 `{+8=0xa0002, +0x14=2}` → 发送核 `FUN_6f3496b0`）。
    Unpause,
}

/// 网络命令回显（E-0210 命令码域 × E-0213 面② 构造/发送对的记录面；
/// 全部字段查表单一源=netcmd/camstate，不复制字面——测试交叉钉死）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetCommandEcho {
    /// 子码（0x01/0x02）。
    pub subcode: u8,
    /// 命令名（`netcmd::COMMANDS` 行）。
    pub name: &'static str,
    /// 命令码 dword（`netcmd::code(sub)`=对象 +8 域）。
    pub code: u32,
    /// 状态字节（对象 +0x14 域；1=暂停/2=恢复）。
    pub state_byte: u8,
    /// 构造体 VA（`FUN_6f27ed20`/`FUN_6f3011a0`）。
    pub ctor_va: u32,
    /// 发送核 VA（`FUN_6f27df60`/`FUN_6f3496b0`）。
    pub send_core_va: u32,
    /// 泵实时门（`netcmd::realtime_admit`：{0x01,0x02}=WhenIdle——
    /// `[env+0x2a8]` 封锁许可位非零时封锁发射）。
    pub realtime_admit: Option<RealtimeAdmit>,
    /// 键盘激活键面（Enter=0x40090069/param 0；Space=0x40060064/param 0x20）。
    pub key: u32,
    pub key_param: u32,
}

/// 拒绝/未接原因（结构化）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputReject {
    /// 键面未在库（`KeyFace::Unrouted`——E-0094④ 只收已证键面，不造）。
    KeyFaceUnrouted(u32),
    /// 释放无对应按下（press→release→click 链断裂——E-0094④ 激活序）。
    ReleaseWithoutPress(KeyFace),
    /// 重复键无按下态（自动重复只在意料中的按住期）。
    RepeatWithoutPress(KeyFace),
    /// 激活门拦（flags 0x40 / type 非激活路——分发器落默认尾）。
    ActivateBlocked { face: KeyFace, reason: &'static str },
    /// 会话命令被拒（`GameSession::submit` → `Rejected`；载荷=违例说明）。
    SessionRejected {
        direction: ToggleDirection,
        reason: &'static str,
    },
    /// 无会话命令面（UI/glue 域输入——不进 submit；载荷=去向注记）。
    NoSessionCommand { note: &'static str },
}

/// 单次输入的处理结果。
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    /// 按下登记（无命令发射——激活链需 release 完成）。
    KeyDown { face: KeyFace },
    /// 重复键登记（无新激活——激活序要求 release 完成才发 click）。
    KeyRepeat { face: KeyFace },
    /// 切换命令已提交会话（submit 结果透传；回显=命令码域记录）。
    ToggleSubmitted {
        direction: ToggleDirection,
        echo: NetCommandEcho,
        result: CommandResult,
    },
    /// 拒绝（结构化原因）。
    Rejected(InputReject),
}

/// 一条结构化命令记录（成功/失败/登记皆留痕）。
#[derive(Debug, Clone, PartialEq)]
pub struct CommandRecord {
    /// 会话内序号（1 起）。
    pub seq: u32,
    pub family: Family,
    pub outcome: Outcome,
}

impl CommandRecord {
    /// 摘要行（日志/测试输出直用）。
    pub fn summary(&self) -> String {
        let seq = self.seq;
        match &self.outcome {
            Outcome::KeyDown { face } => {
                format!("#{seq} [{:?}] KeyDown {face:?}（登记，无命令）", self.family)
            }
            Outcome::KeyRepeat { face } => {
                format!("#{seq} [{:?}] KeyRepeat {face:?}（无新激活）", self.family)
            }
            Outcome::ToggleSubmitted {
                direction,
                echo,
                result,
            } => format!(
                "#{seq} [{:?}] toggle→{direction:?} cmd=0x{:06x}({}) state={} 发送核=0x{:08x} submit={:?}",
                self.family, echo.code, echo.name, echo.state_byte, echo.send_core_va, result
            ),
            Outcome::Rejected(r) => format!("#{seq} [{:?}] 拒绝：{r:?}", self.family),
        }
    }
}

// ===== 证据契约表（输入事件→命令码锚链；测试机械核对） =====

/// 一行契约（族 → 消费 E-ID → 链节点）。
pub struct ContractRow {
    pub family: Family,
    pub evidence: &'static [&'static str],
    /// 链节点（标签, VA/常量值）。
    pub chain: &'static [(&'static str, u32)],
}

/// 暂停/恢复切换族契约链（VA 全部引既有模块常量——单一源不复制）。
pub const PAUSE_TOGGLE_CONTRACT: ContractRow = ContractRow {
    family: Family::PauseToggle,
    evidence: &["E-0094", "E-0101", "E-0210", "E-0213", "E-0167", "E-0192"],
    chain: &[
        (
            "激活门：分发器跳表（type∈{6,10,0x10,0x14}→槽7；flags 0x40 拦）",
            crate::window::pump::targets::JUMPTABLE_INDEX_TABLE as u32,
        ),
        (
            "激活链 press→release→click（按下位 set 体）",
            crate::glue::ctrlrt::targets::PRESS_SET,
        ),
        (
            "fire 链（槽4 守卫→桶走查→观察者槽3，载荷=槽55 注册事件号）",
            0x6f05_6340,
        ),
        (
            "MainPanel case0 PauseButton → 切换钮（CMP [this+0x170],0 翻转）",
            pause_vtables::FN_UI_TOGGLE,
        ),
        (
            "Pause 支构造体（+8=0xa0001/+0x14=1）",
            pause_vtables::FN_CTOR_PAUSE,
        ),
        ("Pause 支发送核", pause_vtables::FN_SEND_PAUSE),
        (
            "Unpause 支构造体（+8=0xa0002/+0x14=2）",
            pause_vtables::FN_CTOR_UNPAUSE,
        ),
        ("Unpause 支发送核", pause_vtables::FN_SEND_UNPAUSE),
    ],
};

/// 全部输入族契约表。
pub const INPUT_CONTRACT: [&ContractRow; 1] = [&PAUSE_TOGGLE_CONTRACT];

// ===== 泵 =====

/// 输入泵：把输入事件转成会话命令并产结构化记录。
///
/// 键按下态镜像（Return/Space 各一槽）：激活链=**press→release→click**
/// 顺序组合（E-0094④，`ctrlrt::key_activate`）——重复 KEYDOWN 无 release
/// 不构成新激活（模型推论：激活序要求 release 完成才发 click；引擎分发器
/// 对自动重复键的逐消息处理未证沿留）。
#[derive(Debug, Default)]
pub struct GameInputPump {
    seq: u32,
    /// 按下态镜像（[0]=Return / [1]=Space）。
    down: [bool; 2],
    records: Vec<CommandRecord>,
}

/// 干净激活门（type=6 激活路、flags=0——测试/调用方便捷常量；真实读数
/// 由调用方供给）。
pub const ACTIVATE_GATE_OPEN: ActivateGate = ActivateGate {
    flags: 0,
    obj_type: 6,
};

impl GameInputPump {
    pub fn new() -> Self {
        Self::default()
    }

    /// 全部记录（保序）。
    pub fn records(&self) -> &[CommandRecord] {
        &self.records
    }

    /// 喂入一条输入事件，返回该事件的命令记录（同时留痕）。
    pub fn feed(&mut self, session: &mut GameSession, ev: InputEvent) -> CommandRecord {
        let outcome = match ev {
            InputEvent::Key { vk, kind, gate } => self.key_event(session, vk, kind, &gate),
            InputEvent::Unknown(what) => {
                Outcome::Rejected(InputReject::NoSessionCommand { note: what })
            }
        };
        self.seq += 1;
        let rec = CommandRecord {
            seq: self.seq,
            family: match &outcome {
                Outcome::Rejected(InputReject::KeyFaceUnrouted(_)) => Family::UnknownInput,
                Outcome::Rejected(InputReject::NoSessionCommand { .. }) => Family::UnknownInput,
                _ => Family::PauseToggle,
            },
            outcome,
        };
        self.records.push(rec.clone());
        rec
    }

    fn key_event(
        &mut self,
        session: &mut GameSession,
        vk: u32,
        kind: KeyKind,
        gate: &ActivateGate,
    ) -> Outcome {
        match key_face(vk) {
            face @ (KeyFace::Return | KeyFace::Space) => {
                self.activation_face(session, face, kind, gate)
            }
            KeyFace::Escape => Outcome::Rejected(InputReject::NoSessionCommand { note:
                "ESC 键面经 0x200 键码域帧族键通道（E-0167⑥；与 E-0146 OS 链域分流）——VK 域不造映射" }),
            KeyFace::Tab => Outcome::Rejected(InputReject::NoSessionCommand {
                note: "TAB=焦点导航域（E-0094④ 双链）——无会话命令面",
            }),
            KeyFace::Unrouted => Outcome::Rejected(InputReject::KeyFaceUnrouted(vk)),
        }
    }

    /// 激活键面状态机（Return/Space）：press 登记 → repeat 无新激活 →
    /// release 过激活门后走切换钮。
    fn activation_face(
        &mut self,
        session: &mut GameSession,
        face: KeyFace,
        kind: KeyKind,
        gate: &ActivateGate,
    ) -> Outcome {
        let idx = match face {
            KeyFace::Return => 0,
            KeyFace::Space => 1,
            _ => unreachable!("activation_face 只收 Return/Space"),
        };
        match kind {
            KeyKind::Press => {
                self.down[idx] = true;
                Outcome::KeyDown { face }
            }
            KeyKind::Repeat => {
                if self.down[idx] {
                    Outcome::KeyRepeat { face }
                } else {
                    Outcome::Rejected(InputReject::RepeatWithoutPress(face))
                }
            }
            KeyKind::Release => {
                if !self.down[idx] {
                    return Outcome::Rejected(InputReject::ReleaseWithoutPress(face));
                }
                self.down[idx] = false;
                // 激活门（E-0094④ 分发器 ③：flags 0x40 位拦 + 跳表激活 type 集）。
                if gate.flags & OBJ_FLAGS_NO_ACTIVATE != 0 {
                    return Outcome::Rejected(InputReject::ActivateBlocked {
                        face,
                        reason: "flags 0x40（RETURN 不激活位）",
                    });
                }
                if !is_activate_type(gate.obj_type) {
                    return Outcome::Rejected(InputReject::ActivateBlocked {
                        face,
                        reason: "type 非激活路（跳表字节非 0，落默认尾）",
                    });
                }
                // 激活链完成（press→release→click）→ fire → 屏槽3 case0 →
                // 切换钮 FUN_6f3a53b0。
                self.pause_toggle(session, face)
            }
        }
    }

    /// 切换钮（`FUN_6f3a53b0`）：`CMP [this+0x170],0` 翻转二选一。
    ///
    /// `+0x170` **写方未证**（E-0213 面②沿留；ingame 刀B Violation 注记：
    /// 「切换钮按 +0x170 二选一，不连续同向——按配对语义建模」）——本泵以
    /// 会话暂停旗镜像承载方向（0=未暂停→Pause 支 / 非 0=已暂停→Unpause 支，
    /// 与 `camstate::toggle_branch` 同式），派生命令恒配对，泵路径上
    /// AlreadyPaused/NotPaused 违例不可达（配对语义的模型推论）。
    fn pause_toggle(&mut self, session: &mut GameSession, face: KeyFace) -> Outcome {
        let panel_state = u32::from(session.lifecycle().paused());
        let (direction, echo) = if panel_state == 0 {
            (
                ToggleDirection::Pause,
                toggle_echo(ToggleDirection::Pause, face),
            )
        } else {
            (
                ToggleDirection::Unpause,
                toggle_echo(ToggleDirection::Unpause, face),
            )
        };
        let cmd = match direction {
            ToggleDirection::Pause => SessionCommand::Pause,
            ToggleDirection::Unpause => SessionCommand::Unpause,
        };
        let result = session.submit(cmd);
        match result {
            CommandResult::Rejected(reason) => {
                Outcome::Rejected(InputReject::SessionRejected { direction, reason })
            }
            result => Outcome::ToggleSubmitted {
                direction,
                echo,
                result,
            },
        }
    }
}

/// 切换方向的命令回显（查表单一源：netcmd/camstate/ctrlrt 常量）。
fn toggle_echo(direction: ToggleDirection, face: KeyFace) -> NetCommandEcho {
    let (sub, state, ctor, send) = match direction {
        ToggleDirection::Pause => (
            0x01,
            camstate::PAUSE_STATE_PAUSE,
            pause_vtables::FN_CTOR_PAUSE,
            pause_vtables::FN_SEND_PAUSE,
        ),
        ToggleDirection::Unpause => (
            0x02,
            camstate::PAUSE_STATE_RESUME,
            pause_vtables::FN_CTOR_UNPAUSE,
            pause_vtables::FN_SEND_UNPAUSE,
        ),
    };
    let (key, key_param) = match face {
        KeyFace::Return => (crate::glue::ctrlrt::targets::CLICK_KEY_ACTIVATE, 0),
        KeyFace::Space => (
            crate::glue::ctrlrt::targets::CLICK_KEY_SELF,
            crate::glue::ctrlrt::SPACE_PAYLOAD,
        ),
        _ => (0, 0),
    };
    NetCommandEcho {
        subcode: sub,
        name: netcmd::command_name(sub).expect("0x01/0x02 ∈ COMMANDS 全表"),
        code: netcmd::code(sub),
        state_byte: state,
        ctor_va: ctor,
        send_core_va: send,
        realtime_admit: netcmd::realtime_admit(sub),
        key,
        key_param,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn echo_pairs_match_canon_sources() {
        // 回显与 canon 单一源逐字段对合（camstate 刀3/netcmd 刀4/ingame 刀B）。
        let p = toggle_echo(ToggleDirection::Pause, KeyFace::Return);
        assert_eq!(p.code, camstate::CMD_PAUSE);
        assert_eq!(p.code, crate::glue::ingame::PAUSE_EMIT.cmd);
        assert_eq!(p.state_byte, crate::glue::ingame::PAUSE_EMIT.state_byte);
        assert_eq!(p.send_core_va, crate::glue::ingame::PAUSE_EMIT.send_core_va);
        let u = toggle_echo(ToggleDirection::Unpause, KeyFace::Space);
        assert_eq!(u.code, camstate::CMD_UNPAUSE);
        assert_eq!(u.code, crate::glue::ingame::RESUME_EMIT.cmd);
        assert_eq!(u.state_byte, crate::glue::ingame::RESUME_EMIT.state_byte);
        assert_eq!(
            u.send_core_va,
            crate::glue::ingame::RESUME_EMIT.send_core_va
        );
        // 键面（E-0108④/ctrlrt targets）。
        assert_eq!(p.key, crate::glue::ctrlrt::targets::CLICK_KEY_ACTIVATE);
        assert_eq!(u.key, crate::glue::ctrlrt::targets::CLICK_KEY_SELF);
        assert_eq!(u.key_param, crate::glue::ctrlrt::SPACE_PAYLOAD);
        // 实时门（E-0210：{0x01,0x02}=WhenIdle 惰门）。
        assert_eq!(p.realtime_admit, Some(RealtimeAdmit::WhenIdle));
        assert_eq!(u.realtime_admit, Some(RealtimeAdmit::WhenIdle));
    }

    #[test]
    fn contract_row_anchors_cross_modules() {
        let row = &INPUT_CONTRACT[0];
        assert_eq!(row.family, Family::PauseToggle);
        // MainPanel case0 PauseButton → 切换钮（cases 单一源）。
        let case0 = crate::glue::cases::esc_main_case(0).expect("case0 在表");
        assert_eq!(case0.handler_va, pause_vtables::FN_UI_TOGGLE);
        assert!(row
            .chain
            .iter()
            .any(|(_, va)| *va == pause_vtables::FN_UI_TOGGLE));
        // fire 桶走查（E-0101③ 定案 VA）。
        assert!(row.chain.iter().any(|(_, va)| *va == 0x6f05_6340));
    }
}
