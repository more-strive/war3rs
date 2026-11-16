//! 槽3 事件派发运行期（E-0209③/刀17/G 增补·纯消费零新取证）。
//!
//! 消费面：[`super::slot3`] 的 case 表与 ArmHandler 行 + 原始伪码摘要
//! `evidence/summaries/e0209d17-arm-bodies.txt`（[0]..[18]）与
//! `e0209-hud-cases.txt`（分发器体）。本模块只执行伪码中**直写/直调/序**
//! 已钉定的部分；被调体语义未取证者记 [`Slot3Outcome::pending`] 不执行。
//!
//! 帧槽全部**按偏移键控**（`this+0xNNN`），名字绑定额外可选：
//! slot55 命名的帧（`frames::slot55_anchors`）由调用方按名绑定；无命名
//! 的原始帧（如 Timer +0x198、Log +0x168、Script +0x16c）不得按名猜绑。
//!
//! 伪码调用链记法：`args` 中 [`PREV_CALL_RESULT`]=紧邻上一调用返回值，
//! [`PREV2_CALL_RESULT`]=再上一调用返回值（`uVarN` 链的等义承载）。
//! 显隐：`vt+0xd0`=隐藏、`vt+0xd4`=显示（E-0177 极性；arena `flags_c`
//! 位0 由消费侧 `game_hud` 施加以外的动作只留痕）。

use crate::fdf::cframe::FrameId;

/// 调用链：紧邻上一调用返回值（伪码 `uVarN`）。
pub const PREV_CALL_RESULT: i32 = i32::MIN;
/// 调用链：再上一调用返回值。
pub const PREV2_CALL_RESULT: i32 = i32::MIN + 1;

/// `FUN_6f037350` 返回对象四码门 `+0xc==0x2b61676c ∧ +0x20==0`（E-0209 G）。
pub const FOURCC_GATE_VALUE: u32 = 0x2b61_676c;
/// ChatDialog +0x198 帧 `vt+0xc` 实参（全局 vftable 0x6fb69b44）。
pub const CHAT_HISTORY_VFTABLE: u32 = 0x6f_b6_9b44;
/// LogDialog +0x168 帧 `vt+0xc` 实参（全局 vftable 0x6fb69b9c）。
pub const LOG_VFTABLE: u32 = 0x6f_b6_9b9c;

pub const EVT_TIMER_TICK: u32 = 0x1a_012d;
pub const EVT_MULTIBOARD_FOLD: u32 = 0x1a_0387;
pub const EVT_MULTIBOARD_EXPAND: u32 = 0x1a_0388;
pub const EVT_MULTIBOARD_REBUILD: u32 = 0x1a_0389;
pub const EVT_QUEST_OPEN: u32 = 0x1a_00ca;
pub const EVT_QUEST_CLOSE: u32 = 0x1a_00c9;
pub const EVT_QUEST_ITEM_CLICK: u32 = 0x8;
pub const EVT_QUEST_KEY: u32 = 0x4006_0064;
pub const SCRIPT_ITEM_BASE: u32 = 0xf_0103;

/// 帧槽（`this+偏移`；无命名帧=原始偏移键）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot3FrameSlot {
    /// ChatDialog +0x1a8..+0x1b4 四单选帧（slot55 名在 frames.rs）。
    ChatRadio0,
    ChatRadio1,
    ChatRadio2,
    ChatRadio3,
    /// ChatDialog +0x1b8（slot55 ChatPlayerMenu）。
    ChatMenu,
    /// ChatDialog +0x198（原始帧；evt2 门）。
    ChatHistoryGate,
    /// LogDialog +0x168（原始帧；evt0 门）。
    LogFrame,
    /// TimerDialog +0x198（原始帧；tick 位移门）。
    TimerGate,
    /// TimerDialog +0x194（原始帧；四码取值门）。
    TimerSource,
    /// ScriptDialog +0x16c（原始帧；四码门）。
    ScriptFrame,
    /// CinematicPanel +0x1b4（原始帧；evt1 实参）。
    CinematicFrame,
    /// QuestDialog +0x17c（原始帧；`vt+0x12c`）。
    QuestFrameA,
    /// QuestDialog +0x18c（原始帧；`vt+0x12c`）。
    QuestFrameB,
    /// Multiboard +0x198（slot55 MultiboardBackdrop）。
    MultiboardBackdrop,
    /// Multiboard +0x1a8（slot55 MultiboardListContainer）。
    MultiboardList,
    /// Multiboard +0x168（原始帧；四码宿主门）。
    MultiboardHost,
    /// AllianceSlot +0x194（slot55 UnitsCheckBox）。
    AllianceUnits,
    /// AllianceSlot +0x1a0（slot55 GoldText）。
    AllianceGold,
    /// AllianceSlot +0x1a4（slot55 LumberText）。
    AllianceLumber,
}

impl Slot3FrameSlot {
    pub const ALL: [Slot3FrameSlot; 19] = [
        Self::ChatRadio0,
        Self::ChatRadio1,
        Self::ChatRadio2,
        Self::ChatRadio3,
        Self::ChatMenu,
        Self::ChatHistoryGate,
        Self::LogFrame,
        Self::TimerGate,
        Self::TimerSource,
        Self::ScriptFrame,
        Self::CinematicFrame,
        Self::QuestFrameA,
        Self::QuestFrameB,
        Self::MultiboardBackdrop,
        Self::MultiboardList,
        Self::MultiboardHost,
        Self::AllianceUnits,
        Self::AllianceGold,
        Self::AllianceLumber,
    ];
    pub const COUNT: usize = 19;

    fn index(self) -> usize {
        match self {
            Self::ChatRadio0 => 0,
            Self::ChatRadio1 => 1,
            Self::ChatRadio2 => 2,
            Self::ChatRadio3 => 3,
            Self::ChatMenu => 4,
            Self::ChatHistoryGate => 5,
            Self::LogFrame => 6,
            Self::TimerGate => 7,
            Self::TimerSource => 8,
            Self::ScriptFrame => 9,
            Self::CinematicFrame => 10,
            Self::QuestFrameA => 11,
            Self::QuestFrameB => 12,
            Self::MultiboardBackdrop => 13,
            Self::MultiboardList => 14,
            Self::MultiboardHost => 15,
            Self::AllianceUnits => 16,
            Self::AllianceGold => 17,
            Self::AllianceLumber => 18,
        }
    }

    pub fn is_named(self) -> bool {
        matches!(
            self,
            Self::ChatRadio0
                | Self::ChatRadio1
                | Self::ChatRadio2
                | Self::ChatRadio3
                | Self::ChatMenu
                | Self::MultiboardBackdrop
                | Self::MultiboardList
                | Self::AllianceUnits
                | Self::AllianceGold
                | Self::AllianceLumber
        )
    }
}

/// 全局槽（伪码 `_DAT_` 直写；值由原事件载荷携带）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot3GlobalSlot {
    /// `_DAT_6fb69b4c`（ChatDialog evt2 写 +0x19c）。
    ChatHistoryValue,
    /// `_DAT_6fb69ba4`（LogDialog evt0 写 +0x16c）。
    LogValue,
}

/// 本类对象字位（`this+` 直写）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot3StateBit {
    /// AllianceSlot +0x174（evt0/3 置 1/0；evt1/2 门）。
    AllianceGate,
    /// Multiboard +0x1b8（折叠位 1/0）。
    MultiboardCollapsed,
}

/// Alliance 资源槽（setter 分裂体）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllianceResource {
    /// +0x1a0 GoldText / FUN_6f38d250。
    Gold,
    /// +0x1a4 LumberText / FUN_6f38d400。
    Lumber,
}

/// TimerDialog `+0x19c` 显示值来源（`FUN_6f3b2ef0` 实参）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerValueSource {
    /// 递减后的 +0x19c（`(+0x198)≠0` 分支）。
    Counter,
    /// 常量 0（`FUN_6f3b2ef0(0)` 兜底支）。
    Zero,
}

/// 单条已取证动作（顺序=伪码序）。
#[derive(Debug, Clone, PartialEq)]
pub enum Slot3Action {
    /// `FUN_6f0bf020(evt,this,1)` 标准再发（E-0209 G 生产者）。
    EmitReissue { evt: u32 },
    /// `(*(this+off)) vt+vt(arg)`。
    VtCall {
        frame: FrameId,
        vt: u32,
        arg: Option<i32>,
    },
    /// 直接调用（`args[..argc]`；链值用 PREV 哨兵）。
    Call {
        va: u32,
        args: [i32; 5],
        argc: u8,
    },
    /// 全局槽直写。
    GlobalSlot { slot: Slot3GlobalSlot, value: u32 },
    /// `this+` 字位直写。
    StateBit { bit: Slot3StateBit, value: u32 },
    /// Multiboard 宿主帧 `+0x2c` 直写（四码门内）。
    HostClip { value: u32 },
    /// 0x20 谓词位（`FUN_6f0be2d0`/`FUN_6f0bf2f0` 的等义状态）。
    Predicate { index: u8, on: bool },
    /// ChatDialog +0x1a0 选中下标（命中帧时写）。
    ChatIndex { index: u8 },
    /// `FUN_6f38d030(kind, text, extra)` 转发。
    ChatForward { kind: u8, text: Vec<u8>, extra: u32 },
    /// Timer +0x19c 递减（from→to）。
    TimerCount { from: f32, to: f32 },
    /// `FUN_6f3b2ef0(value)` 显示。
    TimerDisplay {
        value: f32,
        source: TimerValueSource,
    },
    /// `FUN_6f38d250/6f38d400(delta)` 资源 setter 实参。
    AllianceSetter { resource: AllianceResource, delta: i32 },
    /// `FUN_6f3a8050(0|1)` 任务面板镜像实参。
    QuestMirrorArg { arg: u32 },
    /// `FUN_6f222600(idx)` 脚本项选择。
    ScriptItemIndex { index: u32 },
    /// 栈上 `CEvent`（`code`）经 `vt+0x10` 派发。
    StackCEvent { code: u32 },
    /// 本对象 `vt+vt` 无参派发。
    VtDispatch { vt: u32 },
    /// 显隐（0xd0/0xd4 等义；消费侧落 arena `flags_c` 位0）。
    FrameVisibility { frame: FrameId, shown: bool },
}

/// 派发载荷（原事件对象字段 / 外部读数的显式输入）。
#[derive(Debug, Clone, PartialEq)]
pub enum Slot3Payload {
    None,
    /// ChatDialog evt0：evt+0x15/+0x18/+0x98。
    ChatMessage {
        kind: u8,
        text: Vec<u8>,
        extra: u32,
    },
    /// ChatDialog evt1：evt+0xc 帧对象。
    FrameTarget { frame: FrameId },
    /// ChatDialog evt2 / LogDialog evt0：evt+0xNN 标量。
    Scalar { value: u32 },
    /// TimerDialog：evt+0x10 浮点增量 + 四码门。
    TimerTick { delta: f32, fourcc_gate: bool },
    /// AllianceSlot evt0/3：`DAT_6fbe4238+0x30`→`+0x38` 位 + 0x20 谓词。
    AllianceMode { flags: u32, predicate: bool },
    /// AllianceSlot evt1/2：命中帧 + 符号源 + 上界（十分位）。
    AllianceDelta {
        frame: FrameId,
        flag: u32,
        cap_tenth: i32,
    },
    /// QuestDialog 0x40060064：evt+0x10 键码。
    Key { code: u32 },
    /// Multiboard 0x1a0387/88：四码门。
    Multiboard { fourcc_gate: bool },
    /// Multiboard 0x1a0389：`DAT_6fbe4238+0x3e0` 重建门。
    MultiboardRebuild { gate: bool },
    /// ScriptDialog 项事件：四码门。
    Script { fourcc_gate: bool },
    /// QuestDialog 开/关：`FUN_6f399450` 命中。
    Quest { found: bool },
}

/// 管理类（槽3 本类分发器 8 体）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot3Class {
    AllianceSlot,
    ChatDialog,
    LogDialog,
    TimerDialog,
    Multiboard,
    QuestDialog,
    ScriptDialog,
    CinematicPanel,
}

pub fn slot3_class(name: &str) -> Option<Slot3Class> {
    Some(match name {
        "AllianceSlot" => Slot3Class::AllianceSlot,
        "ChatDialog" => Slot3Class::ChatDialog,
        "LogDialog" => Slot3Class::LogDialog,
        "TimerDialog" => Slot3Class::TimerDialog,
        "Multiboard" => Slot3Class::Multiboard,
        "QuestDialog" => Slot3Class::QuestDialog,
        "ScriptDialog" => Slot3Class::ScriptDialog,
        "CinematicPanel" => Slot3Class::CinematicPanel,
        _ => return None,
    })
}

/// 派发结果（`pending`=体语义未取证、未执行的直调/尾段）。
#[derive(Debug, Clone, PartialEq)]
pub enum Slot3Outcome {
    Handled {
        owner: String,
        evt: u32,
        handler: u32,
        ret: i32,
        actions: Vec<Slot3Action>,
        pending: Vec<&'static str>,
    },
    /// 类分发器未命中本事件（体内直返，无动作）。
    NoHandler {
        owner: String,
        evt: u32,
        ret: i32,
    },
    /// 非槽3 本类分发器（组共享/simple 族），不经本运行期。
    NotOwned { owner: String, evt: u32 },
    /// 越界事件转入基类分发器（`FUN_6f0ac020`）。
    Delegated {
        owner: String,
        evt: u32,
        to: u32,
    },
}

impl Slot3Outcome {
    pub fn actions(&self) -> &[Slot3Action] {
        match self {
            Self::Handled { actions, .. } => actions,
            _ => &[],
        }
    }

    pub fn pending(&self) -> &[&'static str] {
        match self {
            Self::Handled { pending, .. } => pending,
            _ => &[],
        }
    }

    pub fn ret(&self) -> Option<i32> {
        match self {
            Self::Handled { ret, .. } | Self::NoHandler { ret, .. } => Some(*ret),
            _ => None,
        }
    }
}

/// AllianceSlot 数值状态（伪码 `this+0x17c/+0x180` 与 `DAT_6fbe6574/6578`
/// 的显式输入承载；setter 体未取证，本状态不由 setter 回写）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AllianceState {
    /// +0x174 门（evt0/3 写）。
    pub gate: bool,
    /// 金累加（十分位；+0x17c）。
    pub gold_acc: i32,
    /// 木累加（十分位；+0x180）。
    pub lumber_acc: i32,
    /// `FUN_6f0576f0()==0` 分支源（+0x168）。
    pub source_a: i32,
    /// `FUN_6f0576f0()!=0` 分支源（+0x16c）。
    pub source_b: i32,
    /// 源选择（true=source_b）。
    pub source_selector_b: bool,
}

/// 事件副作用状态快照。
#[derive(Debug, Clone, PartialEq)]
pub struct Slot3EventState {
    pub chat_selected: Option<u8>,
    pub chat_predicates: [bool; 4],
    pub chat_history_value: u32,
    pub log_value: u32,
    /// TimerDialog +0x19c（秒，浮点递减）。
    pub timer_remaining: f32,
    pub multiboard_collapsed: Option<bool>,
    pub multiboard_host_clip: Option<u32>,
    pub alliance: AllianceState,
    pub script_item_index: Option<u32>,
}

impl Default for Slot3EventState {
    fn default() -> Self {
        Self {
            chat_selected: None,
            chat_predicates: [false; 4],
            chat_history_value: 0,
            log_value: 0,
            timer_remaining: 0.0,
            multiboard_collapsed: None,
            multiboard_host_clip: None,
            alliance: AllianceState::default(),
            script_item_index: None,
        }
    }
}

/// 槽3 事件运行期：帧绑定 + 副作用状态 + 动作留痕。
#[derive(Debug, Clone, Default)]
pub struct Slot3EventRuntime {
    frames: [Option<FrameId>; Slot3FrameSlot::COUNT],
    state: Slot3EventState,
    log: Vec<Slot3Action>,
}

impl Slot3EventRuntime {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn bind(&mut self, slot: Slot3FrameSlot, frame: FrameId) {
        self.frames[slot.index()] = Some(frame);
    }

    pub fn unbind(&mut self, slot: Slot3FrameSlot) {
        self.frames[slot.index()] = None;
    }

    pub fn frame(&self, slot: Slot3FrameSlot) -> Option<FrameId> {
        self.frames[slot.index()]
    }

    pub fn state(&self) -> &Slot3EventState {
        &self.state
    }

    pub fn state_mut(&mut self) -> &mut Slot3EventState {
        &mut self.state
    }

    pub fn log(&self) -> &[Slot3Action] {
        &self.log
    }

    pub fn clear_log(&mut self) {
        self.log.clear();
    }

    /// 金/木累加与源值（伪码外部读数的显式注入）。
    pub fn seed_alliance(&mut self, gold_acc: i32, lumber_acc: i32, source_a: i32, source_b: i32) {
        self.state.alliance.gold_acc = gold_acc;
        self.state.alliance.lumber_acc = lumber_acc;
        self.state.alliance.source_a = source_a;
        self.state.alliance.source_b = source_b;
    }

    pub fn seed_timer(&mut self, remaining: f32) {
        self.state.timer_remaining = remaining;
    }

    /// 槽3 事件派发（顺序与动作见 `e0209d17-arm-bodies.txt` 各体）。
    pub fn dispatch(&mut self, name: &str, evt: u32, payload: &Slot3Payload) -> Slot3Outcome {
        let Some(class) = slot3_class(name) else {
            return Slot3Outcome::NotOwned { owner: name.to_string(), evt };
        };
        let mut ctx = DispatchCtx {
            actions: Vec::new(),
            pending: Vec::new(),
        };
        let ret = match class {
            Slot3Class::AllianceSlot => self.alliance_slot(&mut ctx, evt, payload),
            Slot3Class::ChatDialog => self.chat_dialog(&mut ctx, evt, payload),
            Slot3Class::LogDialog => self.log_dialog(&mut ctx, evt, payload),
            Slot3Class::TimerDialog => self.timer_dialog(&mut ctx, evt, payload),
            Slot3Class::Multiboard => self.multiboard(&mut ctx, evt, payload),
            Slot3Class::QuestDialog => self.quest_dialog(&mut ctx, evt, payload),
            Slot3Class::ScriptDialog => self.script_dialog(&mut ctx, evt, payload),
            Slot3Class::CinematicPanel => self.cinematic_panel(&mut ctx, evt, payload),
        };
        match ret {
            DispatchRet::Handled(ret) => {
                let handler = handler_va(name, evt);
                self.log.extend(ctx.actions.iter().cloned());
                Slot3Outcome::Handled {
                    owner: name.to_string(),
                    evt,
                    handler,
                    ret,
                    actions: ctx.actions,
                    pending: ctx.pending,
                }
            }
            DispatchRet::NoHandler(ret) => Slot3Outcome::NoHandler {
                owner: name.to_string(),
                evt,
                ret,
            },
            DispatchRet::Delegated(to) => Slot3Outcome::Delegated { owner: name.to_string(), evt, to },
        }
    }

    /// AllianceSlot evt0/3 → FUN_6f39ed80（+0x174 门 + 双 0x20 谓词）。
    fn alliance_slot(
        &mut self,
        ctx: &mut DispatchCtx,
        evt: u32,
        payload: &Slot3Payload,
    ) -> DispatchRet {
        match evt {
            0 | 3 => {
                let Slot3Payload::AllianceMode { flags, predicate } = payload else {
                    ctx.pending.push("AllianceSlot evt0/3 载荷缺失（AllianceMode）");
                    return DispatchRet::Handled(1);
                };
                let enable = *predicate && (flags & 0x100) == 0 && ((flags & 0x200) == 0 || *predicate);
                if enable {
                    if let Some(fr) = self.frame(Slot3FrameSlot::AllianceUnits) {
                        ctx.actions.push(Slot3Action::VtCall {
                            frame: fr,
                            vt: 0x10c,
                            arg: Some(1),
                        });
                    } else {
                        ctx.pending.push("+0x194 UnitsCheckBox 帧未绑定（vt+0x10c(1)）");
                    }
                    paint_pair(ctx);
                    for (slot, res) in [
                        (Slot3FrameSlot::AllianceGold, "GoldText"),
                        (Slot3FrameSlot::AllianceLumber, "LumberText"),
                    ] {
                        if let Some(fr) = self.frame(slot) {
                            ctx.actions.push(Slot3Action::VtCall {
                                frame: fr,
                                vt: 0x10c,
                                arg: Some(1),
                            });
                        } else {
                            ctx.pending.push(match res {
                                "GoldText" => "+0x1a0 GoldText 帧未绑定（vt+0x10c(1)）",
                                _ => "+0x1a4 LumberText 帧未绑定（vt+0x10c(1)）",
                            });
                        }
                    }
                    self.state.alliance.gate = true;
                    ctx.actions.push(Slot3Action::StateBit {
                        bit: Slot3StateBit::AllianceGate,
                        value: 1,
                    });
                } else {
                    if *predicate {
                        ctx.actions.push(Slot3Action::Call {
                            va: 0x6f0b_f2f0,
                            args: [0x20, 0, 0, 0, 0],
                            argc: 1,
                        });
                        ctx.actions.push(Slot3Action::Call {
                            va: 0x6f0a_c320,
                            args: [0; 5],
                            argc: 0,
                        });
                        ctx.pending.push("6f0ac320 体语义未取证（谓词关闭尾调用）");
                    }
                    if let Some(fr) = self.frame(Slot3FrameSlot::AllianceUnits) {
                        ctx.actions.push(Slot3Action::VtCall {
                            frame: fr,
                            vt: 0x10c,
                            arg: Some(0),
                        });
                    } else {
                        ctx.pending.push("+0x194 UnitsCheckBox 帧未绑定（vt+0x10c(0)）");
                    }
                    ctx.actions.push(Slot3Action::Call {
                        va: 0x6f38_f820,
                        args: [0; 5],
                        argc: 0,
                    });
                    ctx.pending.push("6f38f820 体语义未取证（关闭支）");
                    paint_pair(ctx);
                    for (slot, res) in [
                        (Slot3FrameSlot::AllianceGold, "GoldText"),
                        (Slot3FrameSlot::AllianceLumber, "LumberText"),
                    ] {
                        if let Some(fr) = self.frame(slot) {
                            ctx.actions.push(Slot3Action::VtCall {
                                frame: fr,
                                vt: 0x10c,
                                arg: Some(0),
                            });
                        } else {
                            ctx.pending.push(match res {
                                "GoldText" => "+0x1a0 GoldText 帧未绑定（vt+0x10c(0)）",
                                _ => "+0x1a4 LumberText 帧未绑定（vt+0x10c(0)）",
                            });
                        }
                    }
                    self.state.alliance.gate = false;
                    ctx.actions.push(Slot3Action::StateBit {
                        bit: Slot3StateBit::AllianceGate,
                        value: 0,
                    });
                }
                ctx.pending.push("6f1c3330 实参=全局 DAT_6fbe4238+0x28（未取证）");
                ctx.pending.push("6f324ad0/6f0a62a0 绘图体语义未取证（实参已按伪码记录）");
                DispatchRet::Handled(1)
            }
            1 | 2 => self.alliance_delta(ctx, evt, payload),
            _ => DispatchRet::NoHandler(1),
        }
    }

    /// AllianceSlot evt1/2 → FUN_6f3a5820（门 + 帧比较 + delta/上界/下溢）。
    fn alliance_delta(
        &mut self,
        ctx: &mut DispatchCtx,
        evt: u32,
        payload: &Slot3Payload,
    ) -> DispatchRet {
        if !self.state.alliance.gate {
            return DispatchRet::NoHandler(0);
        }
        let Slot3Payload::AllianceDelta {
            frame,
            flag,
            cap_tenth,
        } = payload
        else {
            ctx.pending.push("AllianceSlot evt1/2 载荷缺失（AllianceDelta）");
            return DispatchRet::Handled(1);
        };
        let (resource, acc) = if Some(*frame) == self.frame(Slot3FrameSlot::AllianceGold) {
            (AllianceResource::Gold, self.state.alliance.gold_acc)
        } else if Some(*frame) == self.frame(Slot3FrameSlot::AllianceLumber) {
            (AllianceResource::Lumber, self.state.alliance.lumber_acc)
        } else {
            return DispatchRet::NoHandler(0);
        };
        let positive = if evt == 1 { *flag == 1 } else { *flag > 0 };
        let src = if self.state.alliance.source_selector_b {
            self.state.alliance.source_b
        } else {
            self.state.alliance.source_a
        };
        let mut delta = (positive as i32 * 2 - 1) * src;
        if acc + delta < 0 {
            ctx.actions.push(Slot3Action::AllianceSetter {
                resource,
                delta: -acc,
            });
            ctx.pending.push("setter 体（6f38d250/6f38d400）状态效果未取证");
            ctx.pending.push("6f1c3330 实参=全局 DAT_6fbe4238+0x28（未取证）");
            return DispatchRet::Handled(1);
        }
        if *cap_tenth < acc + delta {
            delta = *cap_tenth - acc;
        }
        ctx.actions.push(Slot3Action::AllianceSetter { resource, delta });
        ctx.pending.push("setter 体（6f38d250/6f38d400）状态效果未取证");
        ctx.pending.push("6f039860 上界读数与 DAT_6fbe6574/6578 累加域未取证");
        ctx.pending.push("6f1c3330 实参=全局 DAT_6fbe4238+0x28（未取证）");
        DispatchRet::Handled(1)
    }

    /// ChatDialog 分发器 case 0..3（default 直返 1）。
    fn chat_dialog(
        &mut self,
        ctx: &mut DispatchCtx,
        evt: u32,
        payload: &Slot3Payload,
    ) -> DispatchRet {
        match evt {
            0 => {
                let Slot3Payload::ChatMessage { kind, text, extra } = payload else {
                    ctx.pending.push("ChatDialog evt0 载荷缺失（ChatMessage）");
                    return DispatchRet::Handled(1);
                };
                ctx.actions.push(Slot3Action::ChatForward {
                    kind: *kind,
                    text: text.clone(),
                    extra: *extra,
                });
                ctx.pending.push("6f38d030 体语义未取证（聊天投递）");
                DispatchRet::Handled(1)
            }
            1 => {
                let Slot3Payload::FrameTarget { frame } = payload else {
                    ctx.pending.push("ChatDialog evt1 载荷缺失（FrameTarget）");
                    return DispatchRet::Handled(1);
                };
                let radios = [
                    Slot3FrameSlot::ChatRadio0,
                    Slot3FrameSlot::ChatRadio1,
                    Slot3FrameSlot::ChatRadio2,
                    Slot3FrameSlot::ChatRadio3,
                ];
                for (i, slot) in radios.into_iter().enumerate() {
                    let on = self.frame(slot) == Some(*frame);
                    self.state.chat_predicates[i] = on;
                    ctx.actions.push(Slot3Action::Predicate {
                        index: i as u8,
                        on,
                    });
                    if on {
                        self.state.chat_selected = Some(i as u8);
                        ctx.actions.push(Slot3Action::ChatIndex { index: i as u8 });
                    }
                }
                if let Some(menu) = self.frame(Slot3FrameSlot::ChatMenu) {
                    ctx.actions.push(Slot3Action::VtCall {
                        frame: menu,
                        vt: 0x10c,
                        arg: None,
                    });
                } else {
                    ctx.pending.push("+0x1b8 ChatPlayerMenu 帧未绑定（vt+0x10c）");
                }
                ctx.pending.push("0x20 谓词尾读入参未解（FUN_6f0be360(0x20) 返回值域）");
                DispatchRet::Handled(1)
            }
            2 => {
                let Slot3Payload::Scalar { value } = payload else {
                    ctx.pending.push("ChatDialog evt2 载荷缺失（Scalar）");
                    return DispatchRet::Handled(1);
                };
                if let Some(fr) = self.frame(Slot3FrameSlot::ChatHistoryGate) {
                    self.state.chat_history_value = *value;
                    ctx.actions.push(Slot3Action::GlobalSlot {
                        slot: Slot3GlobalSlot::ChatHistoryValue,
                        value: *value,
                    });
                    ctx.actions.push(Slot3Action::VtCall {
                        frame: fr,
                        vt: 0xc,
                        arg: Some(CHAT_HISTORY_VFTABLE as i32),
                    });
                } else {
                    ctx.pending.push("+0x198 聊天历史帧未绑定（原始帧，未按名猜绑）");
                }
                DispatchRet::Handled(1)
            }
            3 => {
                ctx.pending.push("evt3 +0x1a4=+0x168+[menu+0x1f0]*4 表索引未取证");
                DispatchRet::Handled(1)
            }
            _ => DispatchRet::NoHandler(1),
        }
    }

    /// LogDialog：evt0 直写全局 + 帧 vt+0xc；其余直返 1。
    fn log_dialog(
        &mut self,
        ctx: &mut DispatchCtx,
        evt: u32,
        payload: &Slot3Payload,
    ) -> DispatchRet {
        if evt != 0 {
            return DispatchRet::NoHandler(1);
        }
        let Slot3Payload::Scalar { value } = payload else {
            ctx.pending.push("LogDialog evt0 载荷缺失（Scalar）");
            return DispatchRet::Handled(1);
        };
        if let Some(fr) = self.frame(Slot3FrameSlot::LogFrame) {
            self.state.log_value = *value;
            ctx.actions.push(Slot3Action::GlobalSlot {
                slot: Slot3GlobalSlot::LogValue,
                value: *value,
            });
            ctx.actions.push(Slot3Action::VtCall {
                frame: fr,
                vt: 0xc,
                arg: Some(LOG_VFTABLE as i32),
            });
        } else {
            ctx.pending.push("+0x168 日志帧未绑定（原始帧，未按名猜绑）");
        }
        DispatchRet::Handled(1)
    }

    /// TimerDialog 0x1a012d：分发器递减 +0x19c → 臂体显示值三选一。
    fn timer_dialog(
        &mut self,
        ctx: &mut DispatchCtx,
        evt: u32,
        payload: &Slot3Payload,
    ) -> DispatchRet {
        if evt != EVT_TIMER_TICK {
            return DispatchRet::NoHandler(1);
        }
        let Slot3Payload::TimerTick {
            delta,
            fourcc_gate,
        } = payload
        else {
            ctx.pending.push("TimerDialog 载荷缺失（TimerTick）");
            return DispatchRet::Handled(1);
        };
        let ticked = self.frame(Slot3FrameSlot::TimerGate).is_some();
        if ticked {
            let from = self.state.timer_remaining;
            let to = from - *delta;
            self.state.timer_remaining = to;
            ctx.actions.push(Slot3Action::TimerCount { from, to });
            ctx.actions.push(Slot3Action::TimerDisplay {
                value: to,
                source: TimerValueSource::Counter,
            });
            DispatchRet::Handled(1)
        } else if self.frame(Slot3FrameSlot::TimerSource).is_some() && *fourcc_gate {
            ctx.actions.push(Slot3Action::Call {
                va: 0x6f21_5560,
                args: [0; 5],
                argc: 0,
            });
            ctx.pending.push("FUN_6f215560 外部取值体未取证（四码命中支；显示值未生成）");
            DispatchRet::Handled(1)
        } else {
            ctx.actions.push(Slot3Action::TimerDisplay {
                value: 0.0,
                source: TimerValueSource::Zero,
            });
            DispatchRet::Handled(1)
        }
    }

    /// Multiboard 折叠/展开/重建（体见 [16]/[17]/[18]）。
    fn multiboard(
        &mut self,
        ctx: &mut DispatchCtx,
        evt: u32,
        payload: &Slot3Payload,
    ) -> DispatchRet {
        match evt {
            EVT_MULTIBOARD_FOLD | EVT_MULTIBOARD_EXPAND => {
                let Slot3Payload::Multiboard { fourcc_gate } = payload else {
                    ctx.pending.push("Multiboard 折叠/展开载荷缺失（Multiboard）");
                    return DispatchRet::Handled(1);
                };
                let fold = evt == EVT_MULTIBOARD_FOLD;
                ctx.actions.push(Slot3Action::EmitReissue {
                    evt: if fold {
                        EVT_MULTIBOARD_EXPAND
                    } else {
                        EVT_MULTIBOARD_FOLD
                    },
                });
                if fold {
                    self.push_visibility(ctx, Slot3FrameSlot::MultiboardBackdrop, false);
                    self.push_visibility(ctx, Slot3FrameSlot::MultiboardList, false);
                    paint_multiboard(ctx);
                    self.set_collapsed(ctx, true);
                    self.multiboard_host(ctx, *fourcc_gate, 1);
                    multiboard_tail(ctx, true);
                } else {
                    paint_multiboard(ctx);
                    self.push_visibility(ctx, Slot3FrameSlot::MultiboardBackdrop, true);
                    self.push_visibility(ctx, Slot3FrameSlot::MultiboardList, true);
                    self.set_collapsed(ctx, false);
                    self.multiboard_host(ctx, *fourcc_gate, 0);
                    multiboard_tail(ctx, false);
                }
                DispatchRet::Handled(1)
            }
            EVT_MULTIBOARD_REBUILD => {
                let Slot3Payload::MultiboardRebuild { gate } = payload else {
                    ctx.pending.push("Multiboard 重建载荷缺失（MultiboardRebuild）");
                    return DispatchRet::Handled(1);
                };
                if *gate {
                    ctx.pending.push("6f3c1420 重建体（12 槽位掩码/行色表）未逐项取证");
                    ctx.actions.push(Slot3Action::Call {
                        va: 0x6f3c_0140,
                        args: [0; 5],
                        argc: 0,
                    });
                }
                ctx.actions.push(Slot3Action::Call {
                    va: 0x6f77_1125,
                    args: [0; 5],
                    argc: 0,
                });
                DispatchRet::Handled(1)
            }
            _ => DispatchRet::NoHandler(1),
        }
    }

    fn push_visibility(&self, ctx: &mut DispatchCtx, slot: Slot3FrameSlot, shown: bool) {
        if let Some(fr) = self.frame(slot) {
            ctx.actions.push(Slot3Action::FrameVisibility { frame: fr, shown });
        } else {
            let why = match slot {
                Slot3FrameSlot::MultiboardBackdrop => "+0x198 MultiboardBackdrop 帧未绑定",
                _ => "+0x1a8 MultiboardListContainer 帧未绑定",
            };
            ctx.pending.push(why);
        }
    }

    fn set_collapsed(&mut self, ctx: &mut DispatchCtx, collapsed: bool) {
        self.state.multiboard_collapsed = Some(collapsed);
        ctx.actions.push(Slot3Action::StateBit {
            bit: Slot3StateBit::MultiboardCollapsed,
            value: collapsed as u32,
        });
    }

    fn multiboard_host(&mut self, ctx: &mut DispatchCtx, fourcc_gate: bool, value: u32) {
        if self.frame(Slot3FrameSlot::MultiboardHost).is_some() && fourcc_gate {
            self.state.multiboard_host_clip = Some(value);
            ctx.actions.push(Slot3Action::HostClip { value });
        } else if self.frame(Slot3FrameSlot::MultiboardHost).is_none() {
            ctx.pending.push("+0x168 宿主帧未绑定（原始帧，四码门）");
        }
    }

    /// QuestDialog 0x1a00ca/0x1a00c9/evt8/0x40060064。
    fn quest_dialog(
        &mut self,
        ctx: &mut DispatchCtx,
        evt: u32,
        payload: &Slot3Payload,
    ) -> DispatchRet {
        match evt {
            EVT_QUEST_OPEN | EVT_QUEST_CLOSE => {
                let Slot3Payload::Quest { found } = payload else {
                    ctx.pending.push("QuestDialog 开/关载荷缺失（Quest）");
                    return DispatchRet::Handled(1);
                };
                for _ in 0..2 {
                    ctx.actions.push(Slot3Action::Call {
                        va: 0x6f3b_ef50,
                        args: [0; 5],
                        argc: 0,
                    });
                }
                ctx.pending.push("6f3bef50 体语义未取证（双调用）");
                if *found {
                    ctx.pending.push("FUN_6f399450 返回对象 +0x4c=1 直写（对象未取证）");
                }
                let arg = (evt == EVT_QUEST_CLOSE) as u32;
                ctx.actions.push(Slot3Action::QuestMirrorArg { arg });
                ctx.pending.push("6f3a8050 体语义未取证（镜像实参已记录）");
                for slot in [Slot3FrameSlot::QuestFrameA, Slot3FrameSlot::QuestFrameB] {
                    if let Some(fr) = self.frame(slot) {
                        ctx.actions.push(Slot3Action::VtCall {
                            frame: fr,
                            vt: 0x12c,
                            arg: None,
                        });
                    } else {
                        ctx.pending.push(match slot {
                            Slot3FrameSlot::QuestFrameA => "+0x17c 任务帧未绑定（vt+0x12c）",
                            _ => "+0x18c 任务帧未绑定（vt+0x12c）",
                        });
                    }
                }
                DispatchRet::Handled(1)
            }
            EVT_QUEST_ITEM_CLICK => {
                ctx.actions.push(Slot3Action::StackCEvent { code: 0x1a_00cb });
                ctx.actions.push(Slot3Action::VtDispatch { vt: 0x10 });
                DispatchRet::Handled(1)
            }
            EVT_QUEST_KEY => {
                let Slot3Payload::Key { code } = payload else {
                    ctx.pending.push("QuestDialog 键载荷缺失（Key）");
                    return DispatchRet::Handled(1);
                };
                match *code {
                    0x200 => {
                        ctx.actions.push(Slot3Action::Call {
                            va: 0x6f33_b500,
                            args: [0; 5],
                            argc: 0,
                        });
                        ctx.actions.push(Slot3Action::Call {
                            va: 0x6f34_f3a0,
                            args: [0; 5],
                            argc: 0,
                        });
                        ctx.actions.push(Slot3Action::Call {
                            va: 0x6f35_6e50,
                            args: [0; 5],
                            argc: 0,
                        });
                        ctx.pending.push("6f33b500/6f34f3a0 体语义未取证");
                        ctx.pending.push("6f356e50 读他对象 +0x1b8/+0x1bc/+0x1c4（this 未取证）");
                        DispatchRet::Handled(1)
                    }
                    0x201 => {
                        ctx.actions.push(Slot3Action::Call {
                            va: 0x6f33_b500,
                            args: [0; 5],
                            argc: 0,
                        });
                        ctx.actions.push(Slot3Action::StackCEvent { code: 0x1a_00cb });
                        ctx.actions.push(Slot3Action::VtDispatch { vt: 0x10 });
                        ctx.pending.push("6f33b500 体语义未取证");
                        DispatchRet::Handled(1)
                    }
                    _ => DispatchRet::NoHandler(0),
                }
            }
            _ => DispatchRet::NoHandler(1),
        }
    }

    /// ScriptDialog：[0xf0103,0xf010e] 项选择；越界转基类。
    fn script_dialog(
        &mut self,
        ctx: &mut DispatchCtx,
        evt: u32,
        payload: &Slot3Payload,
    ) -> DispatchRet {
        let in_range = evt > 0xf_0102 && evt - SCRIPT_ITEM_BASE < 0xc;
        if !in_range {
            return DispatchRet::Delegated(0x6f0a_c020);
        }
        let idx = evt - SCRIPT_ITEM_BASE;
        let Slot3Payload::Script { fourcc_gate } = payload else {
            ctx.pending.push("ScriptDialog 载荷缺失（Script）");
            return DispatchRet::Handled(1);
        };
        if self.frame(Slot3FrameSlot::ScriptFrame).is_some() && *fourcc_gate {
            self.state.script_item_index = Some(idx);
            ctx.actions.push(Slot3Action::ScriptItemIndex { index: idx });
        } else if self.frame(Slot3FrameSlot::ScriptFrame).is_none() {
            ctx.pending.push("+0x16c 脚本帧未绑定（原始帧，四码门）");
        }
        ctx.actions.push(Slot3Action::VtDispatch { vt: 0xd0 });
        ctx.actions.push(Slot3Action::Call {
            va: 0x6f34_f3a0,
            args: [0; 5],
            argc: 0,
        });
        ctx.actions.push(Slot3Action::Call {
            va: 0x6f35_6e50,
            args: [0; 5],
            argc: 0,
        });
        ctx.pending.push("6f222600 体语义未取证（项选择）");
        ctx.pending.push("6f34f3a0 体语义未取证");
        ctx.pending.push("6f356e50 读他对象 +0x1b8/+0x1bc/+0x1c4（this 未取证）");
        DispatchRet::Handled(1)
    }

    /// CinematicPanel evt0 → 6f392740；evt1 → 6f3afbb0(+0x1b4,0,0)。
    fn cinematic_panel(
        &mut self,
        ctx: &mut DispatchCtx,
        evt: u32,
        _payload: &Slot3Payload,
    ) -> DispatchRet {
        match evt {
            0 => {
                ctx.actions.push(Slot3Action::Call {
                    va: 0x6f39_2740,
                    args: [0; 5],
                    argc: 0,
                });
                ctx.pending.push("6f392740 体语义未取证");
                DispatchRet::Handled(1)
            }
            1 => {
                if let Some(fr) = self.frame(Slot3FrameSlot::CinematicFrame) {
                    ctx.actions.push(Slot3Action::Call {
                        va: 0x6f3a_fbb0,
                        args: [fr.0 as i32, 0, 0, 0, 0],
                        argc: 3,
                    });
                    ctx.pending.push("6f3afbb0 体语义未取证（过场对白帧实参已记录）");
                } else {
                    ctx.pending.push("+0x1b4 过场帧未绑定（原始帧）");
                }
                DispatchRet::Handled(1)
            }
            _ => DispatchRet::NoHandler(1),
        }
    }
}

struct DispatchCtx {
    actions: Vec<Slot3Action>,
    pending: Vec<&'static str>,
}

enum DispatchRet {
    Handled(i32),
    NoHandler(i32),
    Delegated(u32),
}

fn handler_va(name: &str, evt: u32) -> u32 {
    if let Some(arms) = super::slot3_dispatch(name) {
        if let Some(arm) = arms.iter().find(|a| a.evt == evt) {
            return arm.handler;
        }
    }
    // ScriptDialog 区间体（case 表以 0xf0103 为首锚）。
    if name == "ScriptDialog" && evt >= SCRIPT_ITEM_BASE && evt < SCRIPT_ITEM_BASE + 0xc {
        return 0x6f39_efe0;
    }
    0
}

/// `FUN_6f324ad0(0,0,0,1)` + `FUN_6f0a62a0(ret,0,0,0,1)` ×2（Alliance 绘制对）。
fn paint_pair(ctx: &mut DispatchCtx) {
    for _ in 0..2 {
        ctx.actions.push(Slot3Action::Call {
            va: 0x6f32_4ad0,
            args: [0, 0, 0, 1, 0],
            argc: 4,
        });
        ctx.actions.push(Slot3Action::Call {
            va: 0x6f0a_62a0,
            args: [PREV_CALL_RESULT, 0, 0, 0, 1],
            argc: 5,
        });
    }
}

/// Multiboard 公共绘制段：6f0be5a0(0,0) → 6f324ad0(0) → 6f324ad0(0xff,0,r)
/// → 6f0a62a0(r,0xff,0,r2,0)。
fn paint_multiboard(ctx: &mut DispatchCtx) {
    ctx.actions.push(Slot3Action::Call {
        va: 0x6f0b_e5a0,
        args: [0, 0, 0, 0, 0],
        argc: 2,
    });
    ctx.actions.push(Slot3Action::Call {
        va: 0x6f32_4ad0,
        args: [0, 0, 0, 0, 0],
        argc: 1,
    });
    ctx.actions.push(Slot3Action::Call {
        va: 0x6f32_4ad0,
        args: [0xff, 0, PREV_CALL_RESULT, 0, 0],
        argc: 3,
    });
    ctx.actions.push(Slot3Action::Call {
        va: 0x6f0a_62a0,
        args: [PREV_CALL_RESULT, 0xff, 0, PREV2_CALL_RESULT, 0],
        argc: 5,
    });
}

/// Multiboard 尾段：6f023e00() → 6f025a70(0x3c, 折叠==0) → 6f3c0140()。
fn multiboard_tail(ctx: &mut DispatchCtx, collapsed: bool) {
    ctx.actions.push(Slot3Action::Call {
        va: 0x6f02_3e00,
        args: [0; 5],
        argc: 0,
    });
    ctx.actions.push(Slot3Action::Call {
        va: 0x6f02_5a70,
        args: [0x3c, (!collapsed) as i32, 0, 0, 0],
        argc: 2,
    });
    ctx.actions.push(Slot3Action::Call {
        va: 0x6f3c_0140,
        args: [0; 5],
        argc: 0,
    });
}
