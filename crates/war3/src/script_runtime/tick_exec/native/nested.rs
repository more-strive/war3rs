//! native 臂内同步嵌套 VM 调用——核侧续体（E-0211 增补Z 未接项 U1／U4 消费）。
//!
//! 通道协议（VM 侧见 `stream_vm::NativeBridge::{vm_attend, take_nested_call,
//! resume_nested}`）：站在叶处经 [`ArmRealm`] 的 `leaf_request` 登记请求并挂起，
//! 以同一结构化拒因为载体返回（`LEAF_NEEDS_VM`，锚＝各原生体——不参与泵的调用方
//! 仍得结构化拒，无占位槽可泄漏）；VM 取走请求、共享实例跑进入字、结局回填
//! [`TickExecCore::nested_resume`]；帧栈严格嵌套（嵌套运行内再挂起＝压新帧、完成
//! 弹栈把终值交还该层 0x15）。VM 不在场（直调 `try_call`）时 `leaf_request` 仍
//! 结构化停——各站沿用一次性判定路径。
//!
//! 叶结局口径（与域层 `boolexpr_eval::CoreRealm::eval_leaf` 及消费注记Z 有意偏差②
//! 同约定）：`Ok(exit)`→`Ran{status, out}`（状态码==1 取出参原值，否则 0）；
//! `Err(VmError)`（产品面结构化失败，非引擎返回码）→叶 0 续评、停点由 journal 行
//! 承载。每次嵌套运行逐条落 journal：叶＝`ConditionRun{trigger, entry, outcome}`
//! （过滤叶 trigger=0）、枚举动作＝`ActionRun{entry, outcome}`——复用既有变体，
//! 停点表规则自动覆盖。
//!
//! ctx 槽 2 窗口（C6／Z7）：续体帧窗与重入排空围栏窗共用一张窗栈
//! （[`open_window`]／[`close_window`]）——压入序即嵌套序，复原逆序。
//!
//! 逐候选枚举站（E-0211 增补Z C7／Z6——未接项 U1 的枚举面）：含叶过滤式在 VM
//! 在场时逐候选「过滤前门→入窗（压过滤槽）→过滤树求值→收录判定→（动作相）→
//! 出窗」，站侧半体见 [`EnumStation`]、续体帧见 [`EnumFrame`]。
//!
//! 臂内 fire（同 U1 面——`RemovePlayer`／`SetIntegerGameState` 写监视）：逐目标
//! 「分发站前门→压槽 2→点火体（[`bx::TriggerEvalMachine`] Fire 形——条件叶同步
//! 调码）→分发站后段（动作入 0x15 尾排空）→弹槽 2→落 `Dispatched`」，站侧半体见
//! [`FireStation`]、续体帧见 [`FireFrame`]。空码叶＝即时 `InnerCodeEmpty` 计 0
//! （C9，2026-12-06——旧注「U2 结构化停＝Dispatched{EvalBlocked}」作废；`Err`
//! 分支保留为直写形/协议错防面）。**槽 3 不压不清**（Z-2§5 分发站四压 {2,4,5,6}
//! 槽 3 零压——臂内 fire 窗空槽仍空〔GetTriggerPlayer＝0〕、外层已压则沿读）；
//! 槽 6 分量＝目标窗内 `ctx_event_key` 置本 fire 键（GetTriggerEventId/键门读）。

use std::fmt;

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, NestedOutcome, Slot};
use crate::script_runtime::trigger_events::{self, DispatchOutcome};
use crate::script_runtime::trigger_host::{
    HostAccess, PendingAction, TrigObj, TriggerHost, LEAF_NEEDS_VM,
};
use crate::world_runtime::boolexpr::{
    self as bx, EvalBlocked, EvalKind, EvalOutcome, ExprNode, ExprRealm, LeafOutcome, Step,
    TriggerRealm,
};

use super::super::{TickExecCore, TriggerJournalOp};

// ── 子模块注记：native 臂内同步嵌套 VM 调用核（2026-12-11 第三轮拆分班）——
// exec（槽位/窗口 helper、执行行、`ArmFrame`/`EvaluateFrame` 状态机与 `TickExecCore` nested_* API）；
// 协议类型/站 trait/`FireFrame`/`EnumFrame` 状态机/`NestedState`/`ArmRealm` 留根；
// 根段经 `use exec::*` 消费窗口 helper ──
mod exec;
mod region;

use exec::*;
use region::RegionFrame;

/// 嵌套请求种类（回填时的 journal 行形与结局映射）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CallKind {
    /// boolexpr 叶（条件函数／过滤函数）：`ConditionRun`；结局按 C2 映射。
    Leaf,
    /// 枚举动作（逐件）：`ActionRun`；结局照实落档、无条件续跑。
    Action,
    ForceMember { force: i32, member: i32 },
}

/// 嵌套调用请求（进入字＋种类）。
#[derive(Debug, Clone, Copy)]
pub(crate) struct Pending {
    pub entry: u32,
    pub kind: CallKind,
}

/// 帧步进结果：`Suspended`＝在叶处挂起（帧回栈）；`Done`＝本站完成。
pub(crate) enum Flow {
    Suspended,
    Done(Slot),
}

/// 逐候选枚举站的过滤前门。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Gate {
    /// 入窗求值。
    Next,
    /// 跳过（不压过滤槽、不调过滤式）。
    Skip,
    /// 终止枚举（上限到）。
    Stop,
}

/// 逐候选枚举站（臂内续体的站侧半体）。候选＝**调用时快照**（枚举中途集合增删
/// 的原版 walker 语义未取证＝产品面约定沿留）；每件：过滤前门→入窗（压过滤槽：
/// 单位 7／玩家 8／可破坏物 9／物品 0xe）→过滤树求值（叶＝同步嵌套调码）→
/// 收录判定→（动作相：压枚举槽、嵌套跑动作）→出窗（弹过滤槽）。结构化停＝
/// 当前件先出窗（零残留）、不收尾（站的写入只在 [`Self::finish`]）。
pub(crate) trait EnumStation: fmt::Debug {
    /// 本站 native 名与原生体锚（拒因载体）。
    fn name(&self) -> &str;
    fn anchor(&self) -> u32;
    /// 过滤前门（上限／槽状态门）。
    fn before(&mut self, core: &mut TickExecCore, candidate: i32) -> Gate;
    /// 站侧逐候选活过滤指针（`None`＝无活源，用帧捕获过滤句柄；力站＝引擎核
    /// 入口持久化 `[force+0x38]` 的逐迭代活读——E-0211 增补Z-2 Z-2§4
    /// F5.livefilter，BOOLEXPR-4 消费）。
    fn station_filter(&mut self, _core: &mut TickExecCore) -> Option<Option<i32>> {
        None
    }
    /// 候选入窗（压过滤槽）。
    fn enter(&mut self, core: &mut TickExecCore, candidate: i32);
    /// 候选出窗（弹过滤槽）。
    fn leave(&mut self, core: &mut TickExecCore);
    /// 过滤通过后的收录判定（去重／联盟等后置门）：真＝入留集（并进动作相）。
    fn admit(&mut self, _core: &mut TickExecCore, _candidate: i32) -> bool {
        true
    }
    /// 动作相（物品／可破坏物站：压枚举槽、返回动作进入字）；`None`＝无动作相。
    fn act(
        &mut self,
        _core: &mut TickExecCore,
        _candidate: i32,
    ) -> Result<Option<u32>, NativeUnsupported> {
        Ok(None)
    }
    /// 动作跑完（弹枚举槽）。
    fn act_done(&mut self, _core: &mut TickExecCore) {}
    fn action_kind(&self, _candidate: i32) -> CallKind {
        CallKind::Action
    }
    /// 收尾（全部候选过完）：留集交站。
    fn finish(
        self: Box<Self>,
        core: &mut TickExecCore,
        kept: Vec<i32>,
    ) -> Result<Slot, NativeUnsupported>;
}

/// 臂内 fire 站（续体的站侧半体）：全部目标处理完后的收尾（站的写入只在
/// [`Self::finish`]——结构化停／挂起中途零副作用）。
pub(crate) trait FireStation: fmt::Debug {
    /// 本站 native 名与原生体锚（拒因载体）。
    fn name(&self) -> &str;
    fn anchor(&self) -> u32;
    /// Run each target's actions before closing its dispatch context.
    fn run_actions_inline(&self) -> bool {
        false
    }
    /// 收尾。
    fn finish(self: Box<Self>, core: &mut TickExecCore) -> Result<Slot, NativeUnsupported>;
}

/// 挂起帧（站的续体）。
#[derive(Debug)]
pub(crate) enum ArmFrame {
    /// `TriggerEvaluate(t)`：聚合器机（不增计数）；槽 2＝t 窗。
    Evaluate(Box<EvaluateFrame>),
    /// 逐候选枚举站（含叶过滤式／逐件动作）。
    Enum(Box<EnumFrame>),
    /// 臂内 fire（分发站的目标环）。
    Fire(Box<FireFrame>),
    Region(Box<RegionFrame>),
}

/// 臂内 fire 续体帧（[`FireStation`] 的驱动半体）。目标＝(触发器, 事件键) 序。
#[derive(Debug)]
pub(crate) struct FireFrame {
    station: Option<Box<dyn FireStation>>,
    targets: std::vec::IntoIter<(i32, u32)>,
    /// 当前目标（触发器, 键, 槽 2 窗号, 入窗前 `ctx_event_key`——槽 6 分量窗）。
    cur: Option<(i32, u32, usize, Option<u32>)>,
    /// 当前目标的点火体（挂起时在位）。
    machine: Option<bx::TriggerEvalMachine>,
    actions: Option<std::vec::IntoIter<PendingAction>>,
}

/// 点火体一步的推进态：`Suspended`＝叶处挂起；`Next`＝当前目标已收口。
enum Tick {
    Suspended,
    Next,
}

impl FireFrame {
    fn new(station: Box<dyn FireStation>, targets: Vec<(i32, u32)>) -> Self {
        FireFrame {
            station: Some(station),
            targets: targets.into_iter(),
            cur: None,
            machine: None,
            actions: None,
        }
    }

    fn journal(core: &mut TickExecCore, t: i32, key: u32, outcome: DispatchOutcome) {
        core.journal_push(TriggerJournalOp::Dispatched {
            trigger: t,
            key,
            outcome,
        });
    }

    /// 站收尾。
    fn finish(&mut self, core: &mut TickExecCore) -> Result<Flow, EvalBlocked> {
        let station = self
            .station
            .take()
            .expect("fire 续体帧的站已取走（产品面协议错）");
        station
            .finish(core)
            .map(Flow::Done)
            .map_err(|e| EvalBlocked {
                what: e.what,
                anchor: e.anchor,
            })
    }

    /// 当前目标收口（弹槽 2＋复原槽 6 分量窗的 `ctx_event_key`）。
    fn close(&mut self, core: &mut TickExecCore) {
        if let Some((_, _, window, saved_key)) = self.cur.take() {
            core.ctx_event_key = saved_key;
            close_window(core, window);
        }
    }

    /// 当前目标的点火体一步（`leaf=None`＝首步／`Some`＝叶回填）；点火体跑完＝
    /// 分发站后段（动作入队）＋落 `Dispatched`＋收口。
    fn ignite(
        &mut self,
        core: &mut TickExecCore,
        leaf: Option<&LeafOutcome>,
    ) -> Result<Tick, EvalBlocked> {
        let (t, key, ..) = self.cur.expect("点火时无入窗目标（产品面协议错）");
        let machine = self.machine.as_mut().expect("点火体不在位（产品面协议错）");
        let step = match leaf {
            None => machine.step(&mut ArmRealm::new(core, t)),
            Some(leaf) => machine.resume(&mut ArmRealm::new(core, t), leaf),
        };
        match step {
            Ok(Step::Suspended) => Ok(Tick::Suspended),
            Ok(Step::Done(EvalOutcome::Fired(fired))) => {
                self.machine = None;
                let (eval_count, exec_count) = {
                    let realm = ArmRealm::new(core, t);
                    (realm.eval_count_058(), realm.exec_count_05c())
                };
                // 门关＝未评估、未过（点火体 kind==0 即返——不进聚合器）。
                let outcome = trigger_events::dispatch_post(
                    &mut ArmRealm::new(core, t),
                    trigger_events::ActionRing::NestedRing,
                    false,
                    fired.gate_open,
                    fired.gate_open,
                    fired.gate_open && fired.run,
                    eval_count,
                    exec_count,
                );
                Self::journal(core, t, key, outcome);
                if let DispatchOutcome::Fired(report) = outcome {
                    if report.actions_queued != 0
                        && self.station.as_ref().is_some_and(|s| s.run_actions_inline())
                    {
                        self.actions = Some(
                            core.host.take_nested_action_tail(report.actions_queued).into_iter(),
                        );
                        return Ok(self.advance_actions(core));
                    }
                }
                self.close(core);
                Ok(Tick::Next)
            }
            Ok(Step::Done(EvalOutcome::Eax(_))) => unreachable!("Fire 机结局恒为 Fired"),
            Err(e) => {
                // 叶位结构化停＝该目标的分发结果（宿主层路径同一结局形）。
                self.machine = None;
                self.close(core);
                Self::journal(
                    core,
                    t,
                    key,
                    DispatchOutcome::EvalBlocked {
                        what: e.what,
                        anchor: e.anchor,
                    },
                );
                Ok(Tick::Next)
            }
        }
    }

    fn advance_actions(&mut self, core: &mut TickExecCore) -> Tick {
        if let Some(action) = self.actions.as_mut().and_then(Iterator::next) {
            core.nested_request(action.entry, CallKind::Action);
            return Tick::Suspended;
        }
        self.actions = None;
        self.close(core);
        Tick::Next
    }

    /// 帧推进（`leaf=None`＝首步／`Some`＝叶回填后）。
    fn run(
        &mut self,
        core: &mut TickExecCore,
        mut leaf: Option<&LeafOutcome>,
    ) -> Result<Flow, EvalBlocked> {
        if self.actions.is_some() && matches!(self.advance_actions(core), Tick::Suspended) {
            return Ok(Flow::Suspended);
        }
        loop {
            if self.cur.is_none() {
                let Some((t, key)) = self.targets.next() else {
                    return self.finish(core);
                };
                // 分发站前段（逐门；拒＝落 Dispatched、下一目标）。
                if let Err(outcome) =
                    trigger_events::dispatch_pre(&mut ArmRealm::new(core, t), key, true)
                {
                    Self::journal(core, t, key, outcome);
                    continue;
                }
                // 上下文四压之槽 2 窗口＝目标触发器（条件叶与动作环同窗）；
                // 槽 6 分量＝目标窗内 `ctx_event_key` 置本 fire 键（分发站四压之
                // {6,键−0x80200}——GetTriggerEventId＝槽 6 读、GetTrainedUnit/
                // GetDyingUnit 等键门＝`0x6f1e5d90`(GetTriggerEventId)+0x80200
                // 段比〔E-0231/E-0269〕；外层键窗复原随收口）。
                let window = open_window(core, t);
                let saved_key = core.ctx_event_key;
                core.ctx_event_key = Some(key);
                self.cur = Some((t, key, window, saved_key));
                self.machine = Some(bx::TriggerEvalMachine::new(EvalKind::Fire));
            }
            match self.ignite(core, leaf)? {
                Tick::Suspended => return Ok(Flow::Suspended),
                Tick::Next => {}
            }
            // 首步已消费（下一目标的首步不带叶回填）。
            leaf = None;
        }
    }

    /// 弃置（VM 运行窗出口的零残留清理）：当前目标收口。
    fn abandon(&mut self, core: &mut TickExecCore) {
        self.close(core);
    }
}

/// 逐候选枚举续体帧（[`EnumStation`] 的驱动半体）。
#[derive(Debug)]
pub(crate) struct EnumFrame {
    station: Option<Box<dyn EnumStation>>,
    /// 过滤树句柄（置空／不可达／非 `bExp` 族＝无过滤＝全过）。
    filter: Option<i32>,
    candidates: std::vec::IntoIter<i32>,
    /// 留集（收录判定通过的候选）。
    kept: Vec<i32>,
    /// 当前入窗候选。
    cur: Option<i32>,
    /// 当前候选的过滤机（过滤相挂起时在位）。
    machine: Option<bx::ExprMachine>,
    /// 动作相（等动作跑完）。
    acting: bool,
}

impl EnumFrame {
    /// `entered`＝调用方已入窗（过滤槽已压）的当前候选——帧自该件接手。
    fn new(
        core: &mut TickExecCore,
        station: Box<dyn EnumStation>,
        filter: i32,
        candidates: Vec<i32>,
        entered: Option<i32>,
    ) -> Self {
        EnumFrame {
            station: Some(station),
            filter: core.host.boolexpr_node(filter).map(|_| filter),
            candidates: candidates.into_iter(),
            kept: Vec::new(),
            cur: entered,
            machine: None,
            acting: false,
        }
    }

    fn station(&mut self) -> &mut dyn EnumStation {
        self.station
            .as_deref_mut()
            .expect("枚举续体帧的站已取走（产品面协议错）")
    }

    /// 当前件出窗。
    fn leave(&mut self, core: &mut TickExecCore) {
        if self.cur.take().is_some() {
            self.station().leave(core);
        }
    }

    /// 收尾（候选取尽／上限终止）。
    fn finish(&mut self, core: &mut TickExecCore) -> Result<Flow, EvalBlocked> {
        let station = self
            .station
            .take()
            .expect("枚举续体帧的站已取走（产品面协议错）");
        station
            .finish(core, std::mem::take(&mut self.kept))
            .map(Flow::Done)
            .map_err(|e| EvalBlocked {
                what: e.what,
                anchor: e.anchor,
            })
    }

    /// 过滤通过后的收录与动作相：`Ok(true)`＝动作请求已登记（挂起）；`Ok(false)`
    /// ＝本件已出窗、续下一件。
    fn admitted(&mut self, core: &mut TickExecCore, candidate: i32) -> Result<bool, EvalBlocked> {
        if !self.station().admit(core, candidate) {
            self.leave(core);
            return Ok(false);
        }
        self.kept.push(candidate);
        let entry = match self.station().act(core, candidate) {
            Ok(entry) => entry,
            Err(e) => {
                self.leave(core);
                return Err(EvalBlocked {
                    what: e.what,
                    anchor: e.anchor,
                });
            }
        };
        let Some(entry) = entry else {
            self.leave(core);
            return Ok(false);
        };
        self.acting = true;
        core.nested_request(entry, self.station().action_kind(candidate));
        Ok(true)
    }

    /// 推进到下一次挂起或收尾。
    fn advance(&mut self, core: &mut TickExecCore) -> Result<Flow, EvalBlocked> {
        loop {
            // 下一件入窗（调用方已入窗的当前件直接接手）。
            if self.cur.is_none() {
                let Some(candidate) = self.candidates.next() else {
                    return self.finish(core);
                };
                match self.station().before(core, candidate) {
                    Gate::Next => {}
                    Gate::Skip => continue,
                    Gate::Stop => return self.finish(core),
                }
                self.station().enter(core, candidate);
                self.cur = Some(candidate);
            }
            let candidate = self.cur.expect("入窗候选缺席（产品面协议错）");
            // 逐候选过滤句柄：站侧活源优先（力站逐迭代活读 [force+0x38]——
            // Z-2§4 F5.livefilter），缺省沿帧捕获（调用时快照形）。
            let live = self.station().station_filter(core);
            let Some(filter) = live.unwrap_or(self.filter) else {
                if self.admitted(core, candidate)? {
                    return Ok(Flow::Suspended);
                }
                continue;
            };
            self.machine = Some(bx::ExprMachine::new(filter));
            match self.machine_step(core, None)? {
                Step::Suspended => return Ok(Flow::Suspended),
                Step::Done(v) => {
                    if v == 0 {
                        self.leave(core);
                        continue;
                    }
                    if self.admitted(core, candidate)? {
                        return Ok(Flow::Suspended);
                    }
                }
            }
        }
    }

    /// 当前候选的过滤机一步（`leaf=None`＝首步／`Some`＝叶回填）。结构化停＝
    /// 当前件先出窗（零残留）。
    fn machine_step(
        &mut self,
        core: &mut TickExecCore,
        leaf: Option<&LeafOutcome>,
    ) -> Result<Step<i32>, EvalBlocked> {
        let machine = self.machine.as_mut().expect("过滤机不在位（产品面协议错）");
        let step = match leaf {
            None => machine.step(&mut ArmRealm::new(core, 0)),
            Some(leaf) => machine.resume(&mut ArmRealm::new(core, 0), leaf),
        };
        match step {
            Ok(Step::Done(_)) => self.machine = None,
            Ok(Step::Suspended) => {}
            Err(e) => {
                self.machine = None;
                self.leave(core);
                return Err(e);
            }
        }
        step
    }

    /// 帧推进（`leaf=None`＝首步／动作跑完后；`Some`＝叶回填后）。
    fn run(
        &mut self,
        core: &mut TickExecCore,
        leaf: Option<&LeafOutcome>,
    ) -> Result<Flow, EvalBlocked> {
        if self.acting {
            self.acting = false;
            self.station().act_done(core);
            self.leave(core);
        } else if leaf.is_some() {
            let candidate = self.cur.expect("叶回填时无入窗候选（产品面协议错）");
            match self.machine_step(core, leaf)? {
                Step::Suspended => return Ok(Flow::Suspended),
                Step::Done(v) => {
                    if v == 0 {
                        self.leave(core);
                    } else if self.admitted(core, candidate)? {
                        return Ok(Flow::Suspended);
                    }
                }
            }
        }
        self.advance(core)
    }

    /// 弃置（VM 运行窗出口的零残留清理）：当前件出窗。
    fn abandon(&mut self, core: &mut TickExecCore) {
        if self.acting {
            self.acting = false;
            self.station().act_done(core);
        }
        self.leave(core);
    }
}

/// 核侧续体通道状态。
#[derive(Debug, Default)]
pub(crate) struct NestedState {
    /// VM 运行窗在场（`vm_attend(true)` 起、出口清）。
    attended: bool,
    /// 挂起帧栈（严格嵌套：任一时刻至多栈顶帧持有未取请求）。
    frames: Vec<ArmFrame>,
    /// 未取的嵌套调用请求。
    pending: Option<Pending>,
    /// 已取走、待回填的请求**栈**（嵌套运行内再取走＝压栈、回填弹栈——journal 行
    /// 需其进入字与种类；取走时的帧栈／批栈深用于清该嵌套运行内的遗留）。
    taken: Vec<Taken>,
    /// 重入排空围栏：已取走的批（栈——内层嵌套环的批在上，先弹尽再回到外层）。
    reentrant: Vec<ReentrantBatch>,
    /// 围栏逐条窗（栈）。
    fences: Vec<Fence>,
    /// ctx 槽 2 窗口栈（帧窗与围栏窗共用——压入序存复原值；下标＝窗号）。
    windows: Vec<i32>,
}

/// 已取走、待回填的一层请求。
#[derive(Debug, Clone, Copy)]
struct Taken {
    pending: Pending,
    /// 取走时的帧栈深（回填时弃置嵌套运行内遗留的挂起帧——防越界）。
    frame_depth: usize,
    /// 取走时的批栈深（回填时清嵌套运行内遗留的批）。
    batch_depth: usize,
}

/// 重入排空一批取走的条目（进入字＋槽 2 窗口目标；按序逐条经围栏运行）。
#[derive(Debug, Default)]
struct ReentrantBatch {
    items: Vec<PendingAction>,
    cursor: usize,
}

/// 重入排空逐条围栏（一条动作运行前后各半）。
#[derive(Debug)]
struct Fence {
    /// 槽 2 窗号（条目触发器；`None`＝无窗）。
    window: Option<usize>,
    /// 围栏·前的批栈深（围栏·后清到此处——本条运行内层环的批不越界）。
    batch_depth: usize,
}

/// `TriggerEvaluate` 续体帧。
#[derive(Debug)]
pub(crate) struct EvaluateFrame {
    trigger: i32,
    /// 槽 2 窗号（窗口收口用）。
    window: usize,
    machine: bx::TriggerEvalMachine,
}

/// 臂内 realm（VM 在场时叶经续体通道同步调码；`trigger`＝续体帧的触发器——帧
/// 首步时尚未入栈，故由帧自带、不读栈顶）。
pub(crate) struct ArmRealm<'a> {
    pub core: &'a mut TickExecCore,
    pub trigger: i32,
}

impl<'a> ArmRealm<'a> {
    pub fn new(core: &'a mut TickExecCore, trigger: i32) -> Self {
        ArmRealm { core, trigger }
    }
}

impl HostAccess for ArmRealm<'_> {
    fn host(&mut self) -> &mut TriggerHost {
        &mut self.core.host
    }

    fn trigger(&self) -> i32 {
        self.trigger
    }
}

impl ExprRealm for ArmRealm<'_> {
    fn boolexpr_node(&self, handle: i32) -> Option<ExprNode> {
        self.core.host.boolexpr_node(handle)
    }

    fn eval_leaf(&mut self, code: u32) -> Result<LeafOutcome, EvalBlocked> {
        // 空码叶＝即时结局（C9——调码体直返 1 不写出参、无 VM 调用、偏差①计 0）；
        // 直写形不用于臂内（须走 leaf_request 续体形）。
        if code == 0 {
            return Ok(LeafOutcome::InnerCodeEmpty);
        }
        Err(TriggerHost::leaf_blocked())
    }

    /// 叶请求：`code==0`→即时 `InnerCodeEmpty`（C9——Z-2§1 定谳：引擎调码体见
    /// 内层码空直返 1 不写出参、无 VM 调用〔F2〕，非结构化停）；VM 不在场→
    /// `LEAF_NEEDS_VM`；否则登记请求、挂起。
    fn leaf_request(&mut self, code: u32) -> Result<Option<LeafOutcome>, EvalBlocked> {
        if code == 0 {
            return Ok(Some(LeafOutcome::InnerCodeEmpty));
        }
        if !self.core.nested.attended {
            return Err(TriggerHost::leaf_blocked());
        }
        self.core.nested_request(code, CallKind::Leaf);
        Ok(None)
    }
}

impl TriggerRealm for ArmRealm<'_> {
    fn eval_count_058(&self) -> u32 {
        self.core.host.trigger_eval_count(self.trigger())
    }

    fn set_eval_count_058(&mut self, v: u32) {
        let t = self.trigger();
        self.core.host.set_trigger_eval_count(t, v);
    }

    fn exec_count_05c(&self) -> u32 {
        self.core.host.trigger_exec_count(self.trigger())
    }

    fn set_exec_count_05c(&mut self, v: u32) {
        let t = self.trigger();
        self.core.host.set_trigger_exec_count(t, v);
    }

    fn last_result_074(&self) -> i32 {
        self.core.host.trigger_last_result(self.trigger())
    }

    fn set_last_result_074(&mut self, v: i32) {
        let t = self.trigger();
        self.core.host.set_trigger_last_result(t, v);
    }

    fn fold_kind(&self) -> i32 {
        self.core.host.kind_source().fold_kind
    }

    fn gate_kind_064(&self) -> i32 {
        let t = self.trigger();
        self.core.host.trigger_gate_kind(t)
    }

    fn cond_inner(&self, index: usize) -> Option<i32> {
        let t = self.trigger();
        self.core.host.trigger_cond_inner(t, index)
    }

    fn take_cond_removals(&mut self) -> Vec<bx::CondRemoval> {
        let t = self.trigger();
        self.core.host.take_trigger_cond_removals(t)
    }
}
