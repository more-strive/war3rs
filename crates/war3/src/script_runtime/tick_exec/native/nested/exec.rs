//! native 臂内同步嵌套 VM 调用核·槽位/窗口 helper、执行行、`ArmFrame`/`EvaluateFrame` 状态机与
//! `TickExecCore` nested_* API（E-0211 增补Z U1/U4；2026-12-11 自 `nested.rs` 外移；
//! 自由函数统一升 `pub(super)`＝原 nested 内私有等价可见域）。

use super::*;

pub(super) fn bool_slot(v: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(v),
    }
}

/// 压 ctx 槽 2（`GetTriggeringTrigger` 读回）——返回复原值。
pub(super) fn push_slot2(core: &mut TickExecCore, v: i32) -> i32 {
    let s = &mut core
        .player_trig_geom
        .triggers
        .event_ctx
        .slot2_triggering_trigger;
    let saved = *s;
    *s = v;
    saved
}

pub(super) fn pop_slot2(core: &mut TickExecCore, saved: i32) {
    core.player_trig_geom
        .triggers
        .event_ctx
        .slot2_triggering_trigger = saved;
}

/// 压 ctx 槽 2 窗口并入窗栈——返回窗号（`close_window` 用）。
pub(super) fn open_window(core: &mut TickExecCore, v: i32) -> usize {
    let saved = push_slot2(core, v);
    core.nested.windows.push(saved);
    core.nested.windows.len() - 1
}

/// 收口窗号及其上的全部窗（帧／围栏同步完成＝恒嵌套，其上只可能是中止遗留——
/// 逆序复原到该窗的保存值；窗已被外层收口则无操作）。
pub(super) fn close_window(core: &mut TickExecCore, window: usize) {
    if window >= core.nested.windows.len() {
        return;
    }
    let saved: Vec<i32> = core.nested.windows.drain(window..).rev().collect();
    for saved in saved {
        pop_slot2(core, saved);
    }
}

/// 嵌套请求结局→（journal 行，叶结局）。不可达＝不调 VM（无行）。
/// **C13 调码壳全形（Z-3§1，2026-12-07）**：本映射＝臂内叶调码壳
/// （`FUN_6f1bfac0`→`FUN_6f7e2fa0` 边界帧半体
/// `crate::script_runtime::stream_vm::CALL_SHELL_OP_LIMIT`）
/// 的落定面——出参清零形＝`return_value.unwrap_or(0)`（超时 rc=2 出参零写＝叶 0
/// 确定面，emu H1.oplimit）；状态臂 1/2/6 销子 VM＝逐调实例 drop（结构面差异
/// 登记）、2 附「Script function timeout!」日志臂＝引擎诊断通道（产品承载＝
/// ConditionRun 行 status=2）；其余码原样（H1.arm3/7/0：1/2/6 之外不销不日志）。
pub(super) fn outcome_row(
    trigger: i32,
    pending: Pending,
    outcome: NestedOutcome,
) -> (Option<TriggerJournalOp>, Option<LeafOutcome>) {
    match (pending.kind, outcome) {
        (CallKind::Leaf, NestedOutcome::Unreachable) => (None, Some(LeafOutcome::Unreachable)),
        (CallKind::Leaf, NestedOutcome::Ran(Ok(exit))) => {
            let leaf = LeafOutcome::Ran {
                status: exit.code as i32,
                out: exit.return_value.unwrap_or(0),
            };
            (
                Some(TriggerJournalOp::ConditionRun {
                    trigger,
                    entry: pending.entry,
                    outcome: Ok(exit),
                }),
                Some(leaf),
            )
        }
        (CallKind::Leaf, NestedOutcome::Ran(Err(e))) => (
            Some(TriggerJournalOp::ConditionRun {
                trigger,
                entry: pending.entry,
                outcome: Err(e),
            }),
            // 产品面结构化失败非引擎返回码——按「状态码≠1」计 0（与域层约定②同）。
            Some(LeafOutcome::Ran { status: 0, out: 0 }),
        ),
        (CallKind::Action | CallKind::ForceMember { .. }, NestedOutcome::Unreachable) => (None, None),
        (CallKind::Action, NestedOutcome::Ran(r)) => (
            Some(TriggerJournalOp::ActionRun {
                entry: pending.entry,
                outcome: r,
            }),
            None,
        ),
        (CallKind::ForceMember { force, member }, NestedOutcome::Ran(outcome)) => (
            Some(TriggerJournalOp::ForGroupMemberRun {
                group: force,
                entry: pending.entry,
                member,
                outcome,
            }),
            None,
        ),
    }
}

impl ArmFrame {
    /// journal 行的触发器（枚举过滤叶＝0）。
    fn trigger(&self) -> i32 {
        match self {
            ArmFrame::Evaluate(f) => f.trigger,
            ArmFrame::Enum(_) => 0,
            ArmFrame::Fire(f) => f.cur.map_or(0, |c| c.0),
            ArmFrame::Region(f) => f.trigger(),
        }
    }

    /// 本站 native 名（拒因载体与结构化停的 name）。
    fn name(&self) -> &str {
        match self {
            ArmFrame::Evaluate(_) => "TriggerEvaluate",
            ArmFrame::Enum(f) => f.station.as_deref().map_or("", |s| s.name()),
            ArmFrame::Fire(f) => f.station.as_deref().map_or("", |s| s.name()),
            ArmFrame::Region(f) => f.name(),
        }
    }

    /// 挂起载体＝本站的结构化拒因（锚＝原生体）。
    fn carrier(&self) -> NativeUnsupported {
        let anchor = match self {
            ArmFrame::Evaluate(_) => bx::va::FN_NATIVE_TRIGGER_EVALUATE,
            ArmFrame::Enum(f) => f.station.as_deref().map_or(0, |s| s.anchor()),
            ArmFrame::Fire(f) => f.station.as_deref().map_or(0, |s| s.anchor()),
            ArmFrame::Region(f) => f.anchor(),
        };
        NativeUnsupported {
            name: self.name().to_string(),
            what: LEAF_NEEDS_VM,
            anchor,
        }
    }

    /// 结构化停（非挂起——如 U2 空码叶）：锚＝证据位。
    fn blocked(&self, e: EvalBlocked) -> NativeUnsupported {
        NativeUnsupported {
            name: self.name().to_string(),
            what: e.what,
            anchor: e.anchor,
        }
    }

    /// 首次推进。
    fn step(&mut self, core: &mut TickExecCore) -> Result<Flow, EvalBlocked> {
        match self {
            ArmFrame::Evaluate(f) => f.run(core, None),
            ArmFrame::Enum(f) => f.run(core, None),
            ArmFrame::Fire(f) => f.run(core, None),
            ArmFrame::Region(f) => f.run(core, None),
        }
    }

    /// 叶结局回填后续跑。
    fn resume_leaf(
        &mut self,
        core: &mut TickExecCore,
        leaf: &LeafOutcome,
    ) -> Result<Flow, EvalBlocked> {
        match self {
            ArmFrame::Evaluate(f) => f.run(core, Some(leaf)),
            ArmFrame::Enum(f) => f.run(core, Some(leaf)),
            ArmFrame::Fire(f) => f.run(core, Some(leaf)),
            ArmFrame::Region(f) => f.run(core, Some(leaf)),
        }
    }

    /// 枚举动作跑完（结局已落档）后续跑。
    fn action_returned(&mut self, core: &mut TickExecCore) -> Result<Flow, EvalBlocked> {
        match self {
            ArmFrame::Evaluate(_) | ArmFrame::Fire(_) => Err(EvaluateFrame::protocol_error()),
            ArmFrame::Enum(f) => f.run(core, None),
            ArmFrame::Region(f) => f.run(core, None),
        }
    }

    /// 弃置（VM 运行窗出口的零残留清理）。
    fn abandon(&mut self, core: &mut TickExecCore) {
        match self {
            ArmFrame::Evaluate(f) => f.close(core),
            ArmFrame::Enum(f) => f.abandon(core),
            ArmFrame::Fire(f) => f.abandon(core),
            ArmFrame::Region(f) => f.abandon(core),
        }
    }
}

impl EvaluateFrame {
    /// 聚合器机推进（`leaf=None`＝首步／`Some`＝叶回填后）。结构化停＝窗口同样
    /// 收口（槽 2 不外泄到后续运行）。
    fn run(
        &mut self,
        core: &mut TickExecCore,
        leaf: Option<&LeafOutcome>,
    ) -> Result<Flow, EvalBlocked> {
        let done = match leaf {
            None => self.machine.step(&mut ArmRealm::new(core, self.trigger)),
            Some(leaf) => self
                .machine
                .resume(&mut ArmRealm::new(core, self.trigger), leaf),
        };
        let done = match done {
            Ok(done) => done,
            Err(e) => {
                self.close(core);
                return Err(e);
            }
        };
        match done {
            Step::Suspended => Ok(Flow::Suspended),
            Step::Done(EvalOutcome::Eax(eax)) => {
                self.close(core);
                Ok(Flow::Done(bool_slot(eax != 0)))
            }
            // Evaluate 机不产 Fired（纯核不变式）。
            Step::Done(EvalOutcome::Fired(_)) => unreachable!("Evaluate 机结局恒为 Eax"),
        }
    }

    /// 收口槽 2 窗。
    fn close(&mut self, core: &mut TickExecCore) {
        close_window(core, self.window);
    }

    fn protocol_error() -> EvalBlocked {
        EvalBlocked {
            what: "动作结局回填到非枚举帧（产品面协议错——非引擎锚）",
            anchor: 0,
        }
    }
}

impl TickExecCore {
    /// VM 运行窗标记（`NativeBridge::vm_attend`）：出口弃置全部挂起帧与围栏残留。
    pub(crate) fn nested_vm_attend(&mut self, on: bool) {
        self.nested.attended = on;
        if !on {
            self.nested.pending = None;
            self.nested.taken.clear();
            while let Some(mut frame) = self.nested.frames.pop() {
                frame.abandon(self);
            }
            self.nested.reentrant.clear();
            self.nested.fences.clear();
            // 余下（无帧归属的）窗逆序复原——最外层保存值最后落定。
            let saved: Vec<i32> = self.nested.windows.drain(..).rev().collect();
            for saved in saved {
                pop_slot2(self, saved);
            }
        }
    }

    /// 重入排空取走一批条目（`NativeBridge::take_reentrant_calls` 后半——上下文入栈）。
    pub(crate) fn nested_reentrant_batch(&mut self, items: &[PendingAction]) {
        self.nested.reentrant.push(ReentrantBatch {
            items: items.to_vec(),
            cursor: 0,
        });
    }

    /// 重入排空逐条围栏·前（动作运行前）：按序取本批下一条，压 ctx 槽 2 窗口
    /// （条目触发器；0＝无窗）。内层嵌套环跑完留下的空批先弹尽。
    pub(crate) fn nested_reentrant_begin(&mut self, entry: u32) {
        while self
            .nested
            .reentrant
            .last()
            .is_some_and(|b| b.cursor >= b.items.len())
        {
            self.nested.reentrant.pop();
        }
        let batch_depth = self.nested.reentrant.len();
        let Some(batch) = self.nested.reentrant.last_mut() else {
            self.nested.fences.push(Fence {
                window: None,
                batch_depth,
            });
            return;
        };
        let item = batch.items.get(batch.cursor).copied();
        batch.cursor += 1;
        debug_assert_eq!(
            item.map(|p| p.entry),
            Some(entry),
            "重入围栏条目错位（产品面协议错）"
        );
        let window = item
            .filter(|p| p.trigger != 0)
            .map(|p| open_window(self, p.trigger));
        self.nested.fences.push(Fence {
            window,
            batch_depth,
        });
    }

    /// 重入排空逐条围栏·后（动作运行后）：清本条运行内层环遗留的批、收口槽 2 窗。
    pub(crate) fn nested_reentrant_end(&mut self) {
        let Some(fence) = self.nested.fences.pop() else {
            return;
        };
        self.nested.reentrant.truncate(fence.batch_depth);
        if let Some(window) = fence.window {
            close_window(self, window);
        }
    }

    /// VM 是否在场（native 臂内续体通道可用——各站据此择路）。
    pub(crate) fn vm_attended(&self) -> bool {
        self.nested.attended
    }

    /// 取走未取的嵌套调用请求（记下当前帧栈／批栈深——回填时清嵌套运行内遗留）。
    pub(crate) fn nested_take_call(&mut self) -> Option<u32> {
        let p = self.nested.pending.take()?;
        self.nested.taken.push(Taken {
            pending: p,
            frame_depth: self.nested.frames.len(),
            batch_depth: self.nested.reentrant.len(),
        });
        Some(p.entry)
    }

    /// 登记嵌套请求（帧内叶／动作处）。
    pub(crate) fn nested_request(&mut self, entry: u32, kind: CallKind) {
        debug_assert!(
            self.nested.pending.is_none(),
            "上一嵌套请求未取走又登记（协议错）"
        );
        self.nested.pending = Some(Pending { entry, kind });
    }

    /// 站入口：首次推进帧——完成＝终值；挂起＝帧入栈＋拒因载体。
    pub(crate) fn nested_start(&mut self, frame: ArmFrame) -> Result<Slot, NativeUnsupported> {
        let mut frame = frame;
        let carrier = frame.carrier();
        match frame.step(self) {
            Ok(Flow::Done(slot)) => Ok(slot),
            Ok(Flow::Suspended) => {
                self.nested.frames.push(frame);
                Err(carrier)
            }
            Err(e) => Err(frame.blocked(e)),
        }
    }

    /// 续体回填（`NativeBridge::resume_nested`）：结局落 journal、帧续跑。嵌套运行
    /// 中止（叶结局被吸收续评）时其内遗留的批与挂起帧一并弃置——不越界到外层。
    pub(crate) fn nested_resume(
        &mut self,
        outcome: NestedOutcome,
    ) -> Result<Slot, NativeUnsupported> {
        let protocol = || NativeUnsupported {
            name: String::new(),
            what: "续体回填时无待回填请求或挂起帧（产品面协议错）",
            anchor: 0,
        };
        let Some(taken) = self.nested.taken.pop() else {
            return Err(protocol());
        };
        self.nested.reentrant.truncate(taken.batch_depth);
        while self.nested.frames.len() > taken.frame_depth {
            if let Some(mut frame) = self.nested.frames.pop() {
                frame.abandon(self);
            }
        }
        let Some(mut frame) = self.nested.frames.pop() else {
            return Err(protocol());
        };
        let trigger = frame.trigger();
        let (row, leaf) = outcome_row(trigger, taken.pending, outcome);
        if let Some(row) = row {
            self.journal_push(row);
        }
        let flow = match leaf {
            Some(leaf) => frame.resume_leaf(self, &leaf),
            None => frame.action_returned(self),
        };
        match flow {
            Ok(Flow::Done(slot)) => Ok(slot),
            Ok(Flow::Suspended) => {
                let carrier = frame.carrier();
                self.nested.frames.push(frame);
                Err(carrier)
            }
            Err(e) => Err(frame.blocked(e)),
        }
    }

    /// 逐候选枚举站入口（VM 在场、含叶过滤式／逐件动作）：首次推进续体帧——
    /// 完成＝终值；挂起＝帧入栈＋拒因载体（站名／原生体锚）。
    pub(crate) fn enum_start_in_arm(
        &mut self,
        station: Box<dyn EnumStation>,
        filter: i32,
        candidates: Vec<i32>,
    ) -> Result<Slot, NativeUnsupported> {
        let frame = EnumFrame::new(self, station, filter, candidates, None);
        self.nested_start(ArmFrame::Enum(Box::new(frame)))
    }

    /// 同上，自调用方**已入窗**（过滤槽已压）的候选接手（`*Counted` 站在首件压槽后
    /// 才遇到叶）；`rest`＝其后余下候选。
    pub(crate) fn enum_start_entered_in_arm(
        &mut self,
        station: Box<dyn EnumStation>,
        filter: i32,
        rest: Vec<i32>,
        entered: i32,
    ) -> Result<Slot, NativeUnsupported> {
        let frame = EnumFrame::new(self, station, filter, rest, Some(entered));
        self.nested_start(ArmFrame::Enum(Box::new(frame)))
    }

    /// 臂内 fire 站入口（VM 在场）：目标环交续体帧——完成＝终值；挂起＝帧入栈＋
    /// 拒因载体（站名／原生体锚）。
    pub(crate) fn fire_start_in_arm(
        &mut self,
        station: Box<dyn FireStation>,
        targets: Vec<(i32, u32)>,
    ) -> Result<Slot, NativeUnsupported> {
        let frame = FireFrame::new(station, targets);
        self.nested_start(ArmFrame::Fire(Box::new(frame)))
    }

    /// `TriggerEvaluate`（0x6f1f90e0→FUN_6f2798b0）臂内形（VM 在场）：压槽 2→
    /// 聚合器→弹槽 2；**不增 [this+0x58]**（C6／Z7）。null→EAX=0。
    pub(crate) fn trigger_evaluate_in_arm(&mut self, t: i32) -> Result<Slot, NativeUnsupported> {
        if !matches!(self.host.object(t), Some(TrigObj::Trigger { .. })) {
            return Ok(bool_slot(false));
        }
        let window = open_window(self, t);
        self.nested_start(ArmFrame::Evaluate(Box::new(EvaluateFrame {
            trigger: t,
            window,
            machine: bx::TriggerEvalMachine::new(EvalKind::Evaluate),
        })))
    }
}
