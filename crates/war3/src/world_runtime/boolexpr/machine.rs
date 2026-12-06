//! 续体形求值机（E-0211 增补Z 未接项 U1／U4 消费——native 臂内同步嵌套 VM 调用
//! 的纯核侧）。
//!
//! [`super::eval_expr`]／[`super::evaluate`]／[`super::fire`] 是直写形：叶经
//! [`ExprRealm::eval_leaf`] 即时取值、整式一次跑完。native 臂内（VM 在场）叶须
//! **同步嵌套调 JASS**（Z5：`CFilterFunc::eval`→调码体→`FUN_6f1bfac0` 同一 Instance
//! 压边界帧跑进入字、EAX＝状态码）：求值走到叶处挂起、把进入字交给 VM 跑、拿结局
//! 回填后续跑。本模块给出三者的显式续体形——调用序、短路、读序与直写形逐句相同
//! （Z2／Z3／Z4／Z7；验收＝`tests/battle_boolexpr_e0211/machine.rs` 对拍）。
//!
//! 纯核边界同直写形：不持 VM、不落 journal。叶的「调码」经
//! [`ExprRealm::leaf_request`] 供给：`Ok(None)`＝挂起（续体原样保留，调用方回填经
//! `resume`）。

use super::{
    aggregate_table, and_mode, leaf_value, CondRemoval, EvalBlocked, ExprNode, ExprRealm,
    FireResult, LeafOutcome, TriggerRealm, NIL,
};

/// 机器一步的结果：`Suspended`＝在叶处挂起（续体保留，经 `resume` 回填后续跑）；
/// `Done(v)`＝整式完成。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step<T> {
    Suspended,
    Done(T),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kont {
    /// `And{左已回值, 右}`：左假短路、否则求右后归一。
    AndRight(i32),
    /// `Or{左已回值, 右}`：左真短路、否则求右后归一。
    OrRight(i32),
    /// 右子式值按非零归一（And／Or 的右值）。
    Norm,
    /// `Not`：子式值取反。
    Not,
}

/// [`super::eval_expr`]（vt+0x78 槽 30 求值体）的显式续体形。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExprMachine {
    /// 当前求值的子式句柄。
    cur: i32,
    /// 续体栈（顶＝最近外层算子）。
    kont: Vec<Kont>,
    /// 挂起旗：叶已请求、结局未回填——挂起中再 `step`＝协议错（防同叶二次请求）。
    suspended: bool,
}

impl ExprMachine {
    pub fn new(handle: i32) -> Self {
        ExprMachine {
            cur: handle,
            kont: Vec::new(),
            suspended: false,
        }
    }

    /// 是否在叶处挂起（结局未回填）。
    pub fn is_suspended(&self) -> bool {
        self.suspended
    }

    /// 当前子式句柄（挂起时＝叶句柄；对账面）。
    pub fn current(&self) -> i32 {
        self.cur
    }

    /// 推进到下一次挂起或完成。
    pub fn step<R: ExprRealm + ?Sized>(&mut self, realm: &mut R) -> Result<Step<i32>, EvalBlocked> {
        if self.suspended {
            return Err(ExprMachine::protocol_error());
        }
        loop {
            let done = match realm.boolexpr_node(self.cur) {
                // 空子式＝0（Or 的左空同此路——Z2「左子式非空且」）。
                None => self.ret(0),
                Some(ExprNode::Base) => self.ret(1),
                Some(ExprNode::Filter { code }) => match realm.leaf_request(code)? {
                    None => {
                        self.suspended = true;
                        return Ok(Step::Suspended);
                    }
                    Some(outcome) => self.ret(leaf_value(&outcome)),
                },
                Some(ExprNode::And { left, right }) => {
                    self.kont.push(Kont::AndRight(right));
                    self.cur = left;
                    None
                }
                Some(ExprNode::Or { left, right }) => {
                    self.kont.push(Kont::OrRight(right));
                    self.cur = left;
                    None
                }
                Some(ExprNode::Not { child }) => {
                    if child == NIL {
                        // 子式空→假（不下降）。
                        self.ret(0)
                    } else {
                        self.kont.push(Kont::Not);
                        self.cur = child;
                        None
                    }
                }
            };
            if let Some(v) = done {
                return Ok(Step::Done(v));
            }
        }
    }

    /// 挂起处回填叶结局并续跑（未挂起即回填＝协议错）。
    pub fn resume<R: ExprRealm + ?Sized>(
        &mut self,
        realm: &mut R,
        outcome: &LeafOutcome,
    ) -> Result<Step<i32>, EvalBlocked> {
        if !self.suspended {
            return Err(ExprMachine::protocol_error());
        }
        self.suspended = false;
        if let Some(v) = self.ret(leaf_value(outcome)) {
            return Ok(Step::Done(v));
        }
        self.step(realm)
    }

    /// 值 `v` 沿续体回填：`Some(结果)`＝整式完成；`None`＝已切换到下一子式。
    fn ret(&mut self, v: i32) -> Option<i32> {
        let mut v = v;
        loop {
            match self.kont.pop() {
                None => return Some(v),
                Some(Kont::AndRight(right)) => {
                    if v != 0 {
                        self.kont.push(Kont::Norm);
                        self.cur = right;
                        return None;
                    }
                }
                Some(Kont::OrRight(right)) => {
                    if v != 0 {
                        v = 1;
                    } else {
                        self.kont.push(Kont::Norm);
                        self.cur = right;
                        return None;
                    }
                }
                Some(Kont::Norm) => v = i32::from(v != 0),
                Some(Kont::Not) => v = i32::from(v == 0),
            }
        }
    }

    fn protocol_error() -> EvalBlocked {
        EvalBlocked {
            what: "续体回填时未挂起（产品面协议错——非引擎锚）",
            anchor: 0,
        }
    }
}

/// 触发器入口种类（C6／Z7）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvalKind {
    /// `TriggerEvaluate` 体 FUN_6f2798b0：聚合器，**不增 [this+0x58]**。
    Evaluate,
    /// 点火体 FUN_6f27c020：`[this+0x58]++`→fire 门 kind==0 即返→聚合器≠0→`[this+0x5c]++`。
    Fire,
}

/// 触发器机的完成结局。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvalOutcome {
    /// 聚合器 EAX（`TriggerEvaluate` 返回值）。
    Eax(i32),
    /// 点火结果（fire）。
    Fired(FireResult),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Stage {
    /// 入口（fire：计数 ++ 与门）。
    Enter,
    /// 折算环：游标 `index` **活读**（Z3 步 4 沿链活走）；`expr`＝当前条件的式机
    /// （`None`＝待读下一条件）。
    Fold {
        and_mode: bool,
        index: usize,
        and_acc: bool,
        or_acc: bool,
        expr: Option<ExprMachine>,
    },
    /// 聚合器（折算裸值已定）。
    Aggregate { raw: i32 },
}

/// [`super::evaluate`]／[`super::fire`] 的显式续体形（折算环＋聚合器）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TriggerEvalMachine {
    kind: EvalKind,
    stage: Stage,
}

impl TriggerEvalMachine {
    pub fn new(kind: EvalKind) -> Self {
        TriggerEvalMachine {
            kind,
            stage: Stage::Enter,
        }
    }

    pub fn kind(&self) -> EvalKind {
        self.kind
    }

    /// 推进到下一次挂起或完成。
    pub fn step<R: TriggerRealm + ?Sized>(
        &mut self,
        realm: &mut R,
    ) -> Result<Step<EvalOutcome>, EvalBlocked> {
        loop {
            match &mut self.stage {
                Stage::Enter => {
                    if self.kind == EvalKind::Fire {
                        realm.set_eval_count_058(realm.eval_count_058().wrapping_add(1));
                        if realm.gate_kind_064() == 0 {
                            return Ok(Step::Done(EvalOutcome::Fired(FireResult {
                                gate_open: false,
                                run: false,
                            })));
                        }
                    }
                    self.stage = Stage::Fold {
                        and_mode: and_mode(realm.fold_kind()),
                        index: 0,
                        and_acc: true,
                        or_acc: false,
                        expr: None,
                    };
                }
                Stage::Fold {
                    and_mode,
                    index,
                    and_acc,
                    or_acc,
                    expr,
                } => {
                    if let Some(m) = expr {
                        match m.step(realm)? {
                            Step::Suspended => return Ok(Step::Suspended),
                            Step::Done(v) => {
                                let r = v != 0;
                                *and_acc &= r;
                                *or_acc |= r;
                                // 删自身／整表清＝走查终止（引擎=节点三清沿 +4 读空
                                // ——C10／F3.remself；与直写形 fold 同判）。
                                if fold_removed_current(realm, *index) {
                                    let raw = i32::from(if *and_mode { *and_acc } else { *or_acc });
                                    self.stage = Stage::Aggregate { raw };
                                } else {
                                    *index += 1;
                                    *expr = None;
                                }
                            }
                        }
                        continue;
                    }
                    // 本条件求值窗前清残留（与直写形 fold 同——上一走查中断的
                    // 未取事件不越窗）。
                    realm.take_cond_removals();
                    match realm.cond_inner(*index) {
                        None => {
                            let raw = i32::from(if *and_mode { *and_acc } else { *or_acc });
                            self.stage = Stage::Aggregate { raw };
                        }
                        // 包装空／内层空计 0（不调）——AND 累计清假、OR 累计不动。
                        Some(inner) if inner == NIL => {
                            *and_acc = false;
                            *index += 1;
                        }
                        Some(inner) => *expr = Some(ExprMachine::new(inner)),
                    }
                }
                Stage::Aggregate { raw } => {
                    // 读序同聚合器：折算环返回后读 first／last（条件函数内的重入写
                    // 对此可见——Z4）。
                    let first = realm.eval_count_058() == 1;
                    let last = realm.last_result_074();
                    let agg = aggregate_table(realm.fold_kind(), first, last, *raw);
                    realm.set_last_result_074(agg.last);
                    if self.kind == EvalKind::Evaluate {
                        return Ok(Step::Done(EvalOutcome::Eax(agg.eax)));
                    }
                    let run = agg.eax != 0;
                    if run {
                        realm.set_exec_count_05c(realm.exec_count_05c().wrapping_add(1));
                    }
                    return Ok(Step::Done(EvalOutcome::Fired(FireResult {
                        gate_open: true,
                        run,
                    })));
                }
            }
        }
    }

    /// 挂起处回填叶结局并续跑（未挂起即回填＝协议错）。
    pub fn resume<R: TriggerRealm + ?Sized>(
        &mut self,
        realm: &mut R,
        outcome: &LeafOutcome,
    ) -> Result<Step<EvalOutcome>, EvalBlocked> {
        match &mut self.stage {
            Stage::Fold {
                and_mode,
                index,
                and_acc,
                or_acc,
                expr,
            } => {
                let Some(m) = expr else {
                    return Err(ExprMachine::protocol_error());
                };
                if !m.is_suspended() {
                    return Err(ExprMachine::protocol_error());
                }
                match m.resume(realm, outcome)? {
                    Step::Suspended => return Ok(Step::Suspended),
                    Step::Done(v) => {
                        let r = v != 0;
                        *and_acc &= r;
                        *or_acc |= r;
                        // 删自身／整表清＝走查终止（同 step 侧——C10）。
                        if fold_removed_current(realm, *index) {
                            let raw = i32::from(if *and_mode { *and_acc } else { *or_acc });
                            self.stage = Stage::Aggregate { raw };
                        } else {
                            *index += 1;
                            *expr = None;
                        }
                    }
                }
            }
            _ => return Err(ExprMachine::protocol_error()),
        }
        self.step(realm)
    }
}

/// 刚求值的条件被删／整表清（增补Z-2 C10 删自身向；删除位＝本下标或整表清）
/// ——折算环走查终止判定，[`super::fold`] 与 [`TriggerEvalMachine`] 同判。
fn fold_removed_current<R: TriggerRealm + ?Sized>(realm: &mut R, index: usize) -> bool {
    realm
        .take_cond_removals()
        .iter()
        .any(|rm: &CondRemoval| rm.clear || rm.pos == index)
}
