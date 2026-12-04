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
    Call { va: u32, args: [i32; 5], argc: u8 },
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
    AllianceSetter {
        resource: AllianceResource,
        delta: i32,
    },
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
    FrameTarget {
        frame: FrameId,
    },
    /// ChatDialog evt2 / LogDialog evt0：evt+0xNN 标量。
    Scalar {
        value: u32,
    },
    /// TimerDialog：evt+0x10 浮点增量 + 四码门。
    TimerTick {
        delta: f32,
        fourcc_gate: bool,
    },
    /// AllianceSlot evt0/3：`DAT_6fbe4238+0x30`→`+0x38` 位 + 0x20 谓词。
    AllianceMode {
        flags: u32,
        predicate: bool,
    },
    /// AllianceSlot evt1/2：命中帧 + 符号源 + 上界（十分位）。
    AllianceDelta {
        frame: FrameId,
        flag: u32,
        cap_tenth: i32,
    },
    /// QuestDialog 0x40060064：evt+0x10 键码。
    Key {
        code: u32,
    },
    /// Multiboard 0x1a0387/88：四码门。
    Multiboard {
        fourcc_gate: bool,
    },
    /// Multiboard 0x1a0389：`DAT_6fbe4238+0x3e0` 重建门。
    MultiboardRebuild {
        gate: bool,
    },
    /// ScriptDialog 项事件：四码门。
    Script {
        fourcc_gate: bool,
    },
    /// QuestDialog 开/关：`FUN_6f399450` 命中。
    Quest {
        found: bool,
    },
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
    NoHandler { owner: String, evt: u32, ret: i32 },
    /// 非槽3 本类分发器（组共享/simple 族），不经本运行期。
    NotOwned { owner: String, evt: u32 },
    /// 越界事件转入基类分发器（`FUN_6f0ac020`）。
    Delegated { owner: String, evt: u32, to: u32 },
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

// ── 子模块注记：槽3 分发入口与八个对话框处理族成文件（`impl Slot3EventRuntime` 分文件承载）；事件键、槽位枚举、载荷/结果与状态结构留根 ──
mod dialogs;
