//! 页面纵向状态机（`glue::pageflow`，P1 页面纵向班·刀3）。
//!
//! 任务口径：每个页面要有**机械状态转换测试**——输入（构建/注册/入屏/事件）
//! 之后屏处于什么相位，只能落在证据闭合的转换上。本模块把这条纪律落成
//! 可执行面：从 [`EventRuntime`] 已有的两份日志（`mgr.log` 的
//! [`ScreenEvent`]、屏注册表 `rt.screens`）**重放**出逐屏相位轨迹，并用
//! 逐屏转换表校验每一步；表外转换=违规（[`FlowError`]），不静默放行。
//!
//! 相位（[`PagePhase`]）：
//! `Absent`（未构建）→ `Built`（工厂链+槽55）→ `Registered`（注册对装载，
//! 仅注册表非空屏要求）→ `Active`（当前屏全局写）→ `Armed`（延迟字段写/
//! 退场路武装——等待消费）→ `Exited`（旧屏卸载）。`Armed` 是本模型唯一
//! 「悬置」相位：目标未证的退场路（如 LMJoin case0x0d 字段驱动 SetScreen）
//! 停在 `Armed` 是**正确终点**，不许被当成 `Exited`。
//!
//! 证据：E-0008（SetScreen 状态机：旧屏卸载→当前屏写）、E-0059③（工厂链）、
//! E-0101/E-0102（注册对装载）、E-0106 无涉、E-0114/E-0121（MM 34 case+
//! 延迟 `+0x250` 写/消费）、E-0120/E-0121/E-0167（Options 24 case+三 tab+
//! `+0x180`）、E-0122（SP 27 case+模式字段 `+0x2c0`）、E-0123（5/6/7/9 路由+
//! 离场旗标；LMCreate Cancel=`FUN_6f2e42f0(8)` 直切）、E-0125（8/11 路由）、
//! E-0126（12/13/14 哨兵/直切/mode=4）、E-0118（15 路由+字段驱动退场）。
//!
//! **未证分支**不在转换表里，集中登记在 [`UNSUPPORTED_BRANCHES`]（结构化
//! Unsupported：屏+分支+理由+证据）；测试逐条断言其「不发生切换」（目标屏
//! 相位不变 / 停在 Armed），不允许用注释代替。

use super::events;
use super::evtrt::EventRuntime;
use super::screenmgr::{ExtEvent, PopupRequest, ScreenEvent};

/// 屏相位（状态机状态集；见模块头）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PagePhase {
    Absent,
    Built,
    Registered,
    Active,
    Armed,
    Exited,
}

impl PagePhase {
    pub fn name(self) -> &'static str {
        match self {
            Self::Absent => "absent",
            Self::Built => "built",
            Self::Registered => "registered",
            Self::Active => "active",
            Self::Armed => "armed",
            Self::Exited => "exited",
        }
    }
}

/// 一步相位转换的**触发类别**（证据口径，不解释实参语义）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepCause {
    /// 工厂链建屏（ScreenBuilt）。
    Build,
    /// 注册对装载（事件表非空屏）。
    Register,
    /// 入屏（CurrentScreenSet）。
    Enter,
    /// 延迟切屏字段写（FUN_6f2e4470 / OK 流 / 模式字段写）。
    DelayedWrite,
    /// 退场路武装（handler=SetScreen 但目标=字段驱动）。
    ExitArmed,
    /// 延迟消费但不切屏（值 1=Loading 跳过 / 0xf=BN Gateways）。
    ConsumeHold,
    /// 旧屏卸载（slot54）。
    Unload,
}

/// 一步相位转换（重放产物）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhaseStep {
    pub screen: u8,
    pub from: PagePhase,
    pub to: PagePhase,
    pub cause: StepCause,
}

/// 表外转换（违规）。`cause` 与 `from/to` 一起构成可复现的失败坐标。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FlowError {
    pub screen: u8,
    pub from: PagePhase,
    pub to: PagePhase,
    pub cause: StepCause,
}

/// 一条允许的转换（逐屏证据）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transition {
    pub screen: u8,
    pub from: PagePhase,
    pub to: PagePhase,
    pub cause: StepCause,
    pub evidence: &'static str,
}

/// 逐屏允许转换表（单一源；`transitions` 按屏展开）。
///
/// 规则化处：注册表非空屏才要求 `Built→Registered`（Title/Loading 注册集
/// 为空——E-0102[0]/[1]）；延迟字段屏（2/3/4）才有 `Active↔Armed` 与
/// `Armed→Exited`；路由屏（5..15）只有 `Active→Armed`（退场路武装）与
/// `Active→Exited`（直切/哨兵/卸载）——**没有** `Armed→Exited`：目标未证的
/// 退场路必须停在 Armed。
pub fn transitions(screen: u8) -> Vec<Transition> {
    let mut v: Vec<Transition> = Vec::new();
    let mut push = |from, to, cause, evidence| {
        v.push(Transition {
            screen,
            from,
            to,
            cause,
            evidence,
        })
    };
    push(
        PagePhase::Absent,
        PagePhase::Built,
        StepCause::Build,
        "E-0059③ 工厂链（就绪门→工厂体→构建器→槽55）",
    );
    push(
        PagePhase::Built,
        PagePhase::Registered,
        StepCause::Register,
        "E-0101/E-0102 注册对三步链",
    );
    push(
        PagePhase::Registered,
        PagePhase::Active,
        StepCause::Enter,
        "E-0008 SetScreen 当前屏写",
    );
    match screen {
        // Title：构造初值首屏；事件 1 切 MainMenu（无返回）。
        0 => {
            push(
                PagePhase::Built,
                PagePhase::Active,
                StepCause::Enter,
                "E-0126⑩ 启动首屏（注册表空，无注册相位）",
            );
            push(
                PagePhase::Active,
                PagePhase::Exited,
                StepCause::Unload,
                "E-0126⑩ 事件1→SetScreen(2) 旧屏卸载",
            );
        }
        // Loading：零 case；装载完成切对局（glue 枚举 0x11 终态）。
        1 => {
            push(
                PagePhase::Built,
                PagePhase::Active,
                StepCause::Enter,
                "E-0102[1] 零注册；E-0212 成功支 SetScreen(1)",
            );
            push(
                PagePhase::Active,
                PagePhase::Exited,
                StepCause::Unload,
                "E-0008 装载完成→对局（glue 枚举 0x11）",
            );
        }
        // MainMenu / Options / SinglePlayer：延迟字段屏。
        2..=4 => {
            push(
                PagePhase::Active,
                PagePhase::Armed,
                StepCause::DelayedWrite,
                "E-0121②/E-0122② 延迟字段写（+0x250/+0x180/+0x2c0）",
            );
            push(
                PagePhase::Armed,
                PagePhase::Active,
                StepCause::ConsumeHold,
                "E-0121② 值 1=Loading 跳过/0xf=BN Gateways（不切屏）",
            );
            push(
                PagePhase::Armed,
                PagePhase::Active,
                StepCause::Enter,
                "E-0008 消费切屏到同屏（SetScreen 同屏不卸载）",
            );
            push(
                PagePhase::Armed,
                PagePhase::Exited,
                StepCause::Unload,
                "E-0121② 消费切屏（旧屏卸载）",
            );
            push(
                PagePhase::Active,
                PagePhase::Exited,
                StepCause::Unload,
                "E-0008 卸载/退出链",
            );
            push(
                PagePhase::Exited,
                PagePhase::Active,
                StepCause::Enter,
                "E-0008 返回已构建屏（再入）",
            );
        }
        // LMLoad：延迟字段屏（case1 写 +0x178 / case7 SetScreen([esi+0x178])
        // 消费——E-0273⑥ D1；形态同 2/3/4 延迟字段族）。
        10 => {
            push(
                PagePhase::Active,
                PagePhase::Armed,
                StepCause::DelayedWrite,
                "E-0273⑥ D1 case1=FUN_6f2e4410(8) 延迟写 +0x178（消费点=case7 CALLERS 行）",
            );
            push(
                PagePhase::Armed,
                PagePhase::Active,
                StepCause::ConsumeHold,
                "consume_delayed_at 值 1=Loading 跳过/0xf=BN Gateways（不切屏）",
            );
            push(
                PagePhase::Armed,
                PagePhase::Active,
                StepCause::Enter,
                "E-0008 消费切屏到同屏（SetScreen 同屏不卸载）",
            );
            push(
                PagePhase::Armed,
                PagePhase::Exited,
                StepCause::Unload,
                "E-0273⑥ D1 case7 离场旗|=1+SetScreen([esi+0x178])（旧屏卸载）",
            );
            push(
                PagePhase::Active,
                PagePhase::Exited,
                StepCause::Unload,
                "E-0008 卸载/退出链",
            );
            push(
                PagePhase::Exited,
                PagePhase::Active,
                StepCause::Enter,
                "E-0008 返回已构建屏（再入）",
            );
        }
        // LMJoin / LMCreate：路由屏 + 返回直切（9 Cancel→8）。
        8 | 9 => {
            push(
                PagePhase::Active,
                PagePhase::Armed,
                StepCause::ExitArmed,
                "E-0125/E-0123 退场路 |=1+SetScreen（目标字段驱动）",
            );
            push(
                PagePhase::Active,
                PagePhase::Exited,
                StepCause::Unload,
                "E-0126③ 直切族（9 case1=FUN_6f2e42f0(8)）/卸载",
            );
            push(
                PagePhase::Exited,
                PagePhase::Active,
                StepCause::Enter,
                "E-0008 返回已构建屏（再入）",
            );
        }
        // 扩屏路由族（5/6/7/11/12/13/14/15）。
        _ => {
            push(
                PagePhase::Active,
                PagePhase::Armed,
                StepCause::ExitArmed,
                "E-0123/E-0125/E-0126/E-0118 退场路武装（目标字段驱动）",
            );
            push(
                PagePhase::Active,
                PagePhase::Exited,
                StepCause::Unload,
                "E-0126③ Cancel 直切族/哨兵退出/卸载",
            );
            push(
                PagePhase::Exited,
                PagePhase::Active,
                StepCause::Enter,
                "E-0008 返回已构建屏（再入）",
            );
        }
    }
    v
}

/// 结构化 Unsupported 分支（未证=不实现，逐条给理由与证据）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnsupportedBranch {
    pub screen: u8,
    /// 分支（输入→期望行为）。
    pub branch: &'static str,
    /// 不实现的理由（缺的是哪类证据）。
    pub reason: &'static str,
    pub evidence: &'static str,
}

/// 未证分支登记表（覆盖任务七页 + 失败/返回面共性）。
pub const UNSUPPORTED_BRANCHES: [UnsupportedBranch; 11] = [
    UnsupportedBranch {
        screen: 0,
        branch: "返回/失败路径",
        reason: "启动首屏无返回无失败分支（槽3 仅事件 1）",
        evidence: "E-0126⑩",
    },
    UnsupportedBranch {
        screen: 1,
        branch: "用户返回（Cancel/ESC）",
        reason: "零按钮零 case；装载失败=弃装归运行期装载流",
        evidence: "E-0102[1]/E-0193",
    },
    UnsupportedBranch {
        screen: 1,
        branch: "LoadingBar 进度值来源",
        reason: "进度值生产方=进程内装载链（运行期），静态链只到查询器",
        evidence: "E-0193/E-0206",
    },
    UnsupportedBranch {
        screen: 2,
        branch: "case0x19 值 0xf → Battle.net Gateways 对话框链",
        reason: "对话框链体未取；本模型只落延后消费事件",
        evidence: "E-0121②/E-0121 未决④",
    },
    UnsupportedBranch {
        screen: 2,
        branch: "弹窗显示链（0x100/0x200 窗型差异）",
        reason: "FUN_6f090b00 逐体未取——只登记请求，不建弹窗 UI",
        evidence: "E-0064/E-0121 未决④",
    },
    UnsupportedBranch {
        screen: 3,
        branch: "槽11 渲染前覆写弹窗显示",
        reason: "同上（请求可报窗型 0x200，显示面未证）",
        evidence: "E-0064 事实②/E-0121 未决④",
    },
    UnsupportedBranch {
        screen: 4,
        branch: "档案增删弹窗显示链",
        reason: "请求行在档（0x07/0x08 窗型 0x200），显示链未证",
        evidence: "E-0122/E-0121 未决④",
    },
    UnsupportedBranch {
        screen: 8,
        branch: "Create/Load → LocalMultiplayerCreate/Load 屏切换",
        reason: "case0/1 只证「装载准备 FUN_6f2e4350」+弹窗，无 SetScreen 调用点行",
        evidence: "E-0125/E-0063",
    },
    UnsupportedBranch {
        screen: 8,
        branch: "Cancel case3 → MainMenu 直切",
        reason: "FUN_6f2e4350(2) 属装载准备族，不是 SetScreen 调用点",
        evidence: "E-0125",
    },
    UnsupportedBranch {
        screen: 9,
        branch: "Play 主路（FUN_6f2cd000 2178B）",
        reason: "网络建房/会话运行期面归 P3",
        evidence: "E-0123/E-0199",
    },
    UnsupportedBranch {
        screen: 9,
        branch: "case4/case6 弹窗窗型与显示",
        reason: "摘要仅记「弹窗/弹窗+注销」，窗型未录",
        evidence: "E-0123 事实⑤",
    },
];

/// 弹窗 UI 生命周期台账记录（`ExtEvent::DialogShown`/`DialogClosed` 的
/// 重放承载——`dialog::face` 宿主接线消费面；非屏相位，不入转换表）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogUiRecord {
    /// 单例显示（`mode`=真窗型域、`kind`=[0x5d] 令牌、`screen_hidden`=
    /// 屏恢复位 [0x5f] 记录、`callback`=显示期钉定的回投目标屏——E-0272）。
    Shown {
        mode: u8,
        kind: u32,
        screen_hidden: bool,
        callback: Option<u8>,
    },
    /// 单例关闭（`replayed=true`=staging 回投在场——事件键 0x40090064；
    /// `kind`=回投 case（[0x5d] 令牌）、`payload`=关闭位 ECX（staging+0x10））。
    Closed {
        kind: u32,
        payload: u32,
        replayed: bool,
    },
}

/// 一屏的重放结果。
#[derive(Debug, Clone, PartialEq)]
pub struct PageFlow {
    /// 24 槽终态相位。
    pub phases: [PagePhase; 24],
    /// 逐屏相位轨迹（按日志序）。
    pub steps: Vec<PhaseStep>,
    /// 表外转换（应为空——非空即证据缺口/实现越界）。
    pub violations: Vec<FlowError>,
    /// 本次运行期发出的弹窗请求（显示面仍 Unsupported）。
    pub popups: Vec<PopupRequest>,
    /// 弹窗 UI 生命周期台账（显示/关闭序，`dialog::face` 消费面）。
    pub dialog: Vec<DialogUiRecord>,
}

impl PageFlow {
    /// 从既有运行期日志重放（零副作用：只读 `mgr.log`/`screens`/`log`）。
    pub fn of(rt: &EventRuntime) -> Self {
        let mut flow = PageFlow {
            phases: [PagePhase::Absent; 24],
            steps: Vec::new(),
            violations: Vec::new(),
            popups: Vec::new(),
            dialog: Vec::new(),
        };
        for ev in rt.mgr.log.iter() {
            match ev {
                ScreenEvent::ScreenBuilt { index, .. } => {
                    flow.step(*index, PagePhase::Built, StepCause::Build);
                }
                ScreenEvent::CurrentScreenSet { index, .. } => {
                    let cur = flow.phases[*index as usize];
                    if cur == PagePhase::Built {
                        let needs_reg = events::screen_events(*index as usize)
                            .map(|row| !row.registrations.is_empty())
                            .unwrap_or(false);
                        if needs_reg && rt.screens[*index as usize].is_some() {
                            flow.step(*index, PagePhase::Registered, StepCause::Register);
                        }
                    }
                    if flow.phases[*index as usize] != PagePhase::Active {
                        flow.step(*index, PagePhase::Active, StepCause::Enter);
                    }
                }
                ScreenEvent::ScreenUnloaded { index, .. } => {
                    if flow.phases[*index as usize] != PagePhase::Absent {
                        flow.step(*index, PagePhase::Exited, StepCause::Unload);
                    }
                }
                ScreenEvent::DelayedWrite { screen, .. } => {
                    flow.step(*screen, PagePhase::Armed, StepCause::DelayedWrite);
                }
                ScreenEvent::DelayedConsumed { screen, value, .. } => {
                    // 值 1/0xf=不切屏（Loading 跳过/BN Gateways）——消费仍
                    // 解除 Armed（悬置结束，屏仍是当前屏）。
                    let hold = *value == 1
                        || *value == crate::glue::screenmgr::targets::DELAYED_BNET_GATEWAYS;
                    if hold && flow.phases[*screen as usize] == PagePhase::Armed {
                        flow.step(*screen, PagePhase::Active, StepCause::ConsumeHold);
                    }
                }
                ScreenEvent::Ext(ExtEvent::ExitSwitchArmed { screen, .. }) => {
                    flow.step(*screen, PagePhase::Armed, StepCause::ExitArmed);
                }
                ScreenEvent::Ext(ExtEvent::PopupRequested {
                    screen,
                    case,
                    buffer_size,
                    display,
                }) => {
                    flow.popups.push(PopupRequest {
                        screen: *screen,
                        case: *case,
                        buffer_size: *buffer_size,
                        display: *display,
                    });
                }
                ScreenEvent::Ext(ExtEvent::DialogShown {
                    mode,
                    kind,
                    screen_hidden,
                    callback,
                }) => {
                    flow.dialog.push(DialogUiRecord::Shown {
                        mode: *mode,
                        kind: *kind,
                        screen_hidden: *screen_hidden,
                        callback: *callback,
                    });
                }
                ScreenEvent::Ext(ExtEvent::DialogClosed {
                    kind,
                    payload,
                    replayed,
                }) => {
                    flow.dialog.push(DialogUiRecord::Closed {
                        kind: *kind,
                        payload: *payload,
                        replayed: *replayed,
                    });
                }
                _ => {}
            }
        }
        flow
    }

    fn step(&mut self, screen: u8, to: PagePhase, cause: StepCause) {
        let from = self.phases[screen as usize];
        if from == to {
            return;
        }
        self.phases[screen as usize] = to;
        self.steps.push(PhaseStep {
            screen,
            from,
            to,
            cause,
        });
        let allowed = transitions(screen)
            .iter()
            .any(|t| t.from == from && t.to == to && t.cause == cause);
        if !allowed {
            self.violations.push(FlowError {
                screen,
                from,
                to,
                cause,
            });
        }
    }

    /// 一屏相位轨迹（`to` 序列；含起点 Absent）。
    pub fn trajectory(&self, screen: u8) -> Vec<PagePhase> {
        let mut v = vec![PagePhase::Absent];
        v.extend(
            self.steps
                .iter()
                .filter(|s| s.screen == screen)
                .map(|s| s.to),
        );
        v
    }

    /// 一屏当前相位。
    pub fn phase(&self, screen: u8) -> PagePhase {
        self.phases[screen as usize]
    }

    /// 是否零违规（正常实现必须为真；违规=实现越过了证据边界）。
    pub fn clean(&self) -> bool {
        self.violations.is_empty()
    }

    /// 一屏的未证分支（结构化 Unsupported 视图）。
    pub fn unsupported(screen: u8) -> impl Iterator<Item = &'static UnsupportedBranch> {
        UNSUPPORTED_BRANCHES
            .iter()
            .filter(move |b| b.screen == screen)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 转换表覆盖支持域全 15 屏，且每屏至少含建/注册/入屏三段（Title/
    /// Loading 注册空=合法例外但仍有 Built→Active 替代段）。
    #[test]
    fn transitions_cover_supported_screens() {
        for screen in crate::glue::screenmgr::SUPPORTED_SCREENS {
            let t = transitions(screen);
            assert!(
                t.iter()
                    .any(|x| x.from == PagePhase::Absent && x.to == PagePhase::Built),
                "屏 {screen} 缺建屏转换"
            );
            assert!(
                t.iter().any(|x| x.to == PagePhase::Active),
                "屏 {screen} 缺入屏转换"
            );
            assert!(
                t.iter().all(|x| !x.evidence.is_empty()),
                "屏 {screen} 转换须挂证据"
            );
        }
    }

    /// 路由屏（5..15，除 8/9）不得出现 Armed→Exited（目标未证的退场路必须
    /// 停在 Armed）。
    #[test]
    fn route_screens_cannot_leave_armed_without_target() {
        for screen in [5u8, 6, 7, 11, 12, 13, 14, 15] {
            assert!(
                !transitions(screen)
                    .iter()
                    .any(|t| t.from == PagePhase::Armed && t.to == PagePhase::Exited),
                "屏 {screen} 不得允许 Armed→Exited"
            );
        }
    }

    /// 未证分支表覆盖任务七页各至少一条，且字段完整。
    #[test]
    fn unsupported_branches_cover_task_pages() {
        for screen in [0u8, 1, 2, 3, 4, 8, 9] {
            assert!(
                PageFlow::unsupported(screen).count() > 0,
                "屏 {screen} 缺 Unsupported 登记"
            );
        }
        for b in UNSUPPORTED_BRANCHES.iter() {
            assert!(!b.branch.is_empty() && !b.reason.is_empty() && !b.evidence.is_empty());
        }
    }
}
