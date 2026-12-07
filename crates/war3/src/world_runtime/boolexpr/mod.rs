//! boolexpr 求值核（E-0211 增补Z 落码契约 C1–C8 消费，2026-12-05）：六类对象
//! 模型（C1）、六求值体（C2／C3）、折算环 FUN_6f278bb0（C4）、聚合器
//! FUN_6f279170（C5）、入口衔接 TriggerEvaluate／TriggerExecute／fire（C6）、
//! kind 来源（C8）；过滤槽号与组枚举逐单位回调门序（C7）见 [`group_enum`]。
//! 增补Z-3 消费（C13–C16，2026-12-07）：调码壳全形归调码面注记
//! （`stream_vm::CALL_SHELL_OP_LIMIT` 等）；槽8 带写契约＝[`slot8_band`]；
//! kind 来源勘误注记见 [`TriggerKindSource`]。
//!
//! 证据：`docs/evidence/e0211.md` 增补Z（Z1–Z9）＋
//! `evidence/summaries/e0211-boolexpr-{static,emu}.txt`＋增补Z-3
//! `e0211-boolexpr-ev3-{static,emu}.txt`；验收＝
//! `tests/battle_boolexpr_e0211.rs`（预期值取 emu 摘要 §E1–§E10/§H 行机械解析）。
//!
//! 纯核边界：本模块不持有 VM、不落 journal——叶求值的「调码」与触发器 `this`
//! 域读写经 [`ExprRealm`]／[`TriggerRealm`] 两 trait 供给（宿主层＝结构化停；
//! 域层＝同步调码；测试＝arena）。引用计数换手（E8 setter 后半、析构槽）＝引擎
//! 内存管理面，产品以所有权代之，不建模。

pub mod group_enum;
pub mod machine;
pub mod slot;
pub mod slot8_band;
pub mod va;

pub use group_enum::{group_callback, GroupGate, GroupOutcome, GroupStep};
pub use machine::{EvalKind, EvalOutcome, ExprMachine, Step, TriggerEvalMachine};
pub use slot8_band::{
    slot8_write, ReqAppRecord, ReqFlushRecord, Slot8Record, RECORD_BYTES, REQFLUSH_KIND_TRIGGER,
    REQFLUSH_TAG, SEQ_BASE, SLOT8_EAX, TEMPLATE_STATION1_KIND_SLOT, TEMPLATE_STATION2_KIND_SLOT,
};

/// 空句柄／空子式槽（引擎＝空指针 0；产品句柄域自 0x1000 起，0 保留为空）。
pub const NIL: i32 = 0;

/// boolexpr 对象（C1）：`boolexpr ::= Expr | Filter(code) | And(l, r) | Or(l, r) |
/// Not(c)`；子式槽可空（setter 对非 `bExp` 族实参置空、null 置空）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExprNode {
    /// CBooleanExpr／CBooleanBinaryOp 实例（两基类求值体皆 `mov eax,1`）。
    Base,
    /// CFilterFunc（`Condition(code)`／`Filter(code)` 同建）：`+0x24`＝code 引用。
    Filter { code: u32 },
    /// CBooleanAnd：`+0x24` 左子式、`+0x28` 右子式。
    And { left: i32, right: i32 },
    /// CBooleanOr：同上布局。
    Or { left: i32, right: i32 },
    /// CBooleanNot：`+0x24` 子式。
    Not { child: i32 },
}

/// 真评估结构化停（产品面——引擎无此态；锚＝证据位）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EvalBlocked {
    pub what: &'static str,
    pub anchor: u32,
}

/// 叶求值结果（C2／Z5 CFilterFunc::eval 的供给面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeafOutcome {
    /// 门序五路之一：code 引用空／句柄不解析／非 `+agl`／休眠——返 1 且不调 VM。
    Unreachable,
    /// 调 VM 返回状态码 `status`、出参原值 `out`（求值体只认状态码 1）。
    Ran { status: i32, out: i32 },
    /// 内层码空（调码体直接返 1、不写出参——求值体读未初始化出参，属原版未定义
    /// 行为面〔E6.stale 残留值不入契约〕）。**有意偏差**：产品计 0（C2 注记）。
    /// 增补Z-2 定谳（Z-2§1 F2）：此路无 VM 调用（门序在 VM 前）——产品在「计 0」
    /// 之外**不结构化停**（C9 消费，2026-12-06——`Condition(null)`/`Filter(null)`
    /// 建非空叶、叶值非恒真非恒假）。
    InnerCodeEmpty,
}

/// 叶真值原值（不归一——归一在各上层算子的 `test`）：`Unreachable`→1；
/// `Ran`→`(状态码==1) ? 出参原值 : 0`；`InnerCodeEmpty`→0（见变体注记）。
pub fn leaf_value(outcome: &LeafOutcome) -> i32 {
    match outcome {
        LeafOutcome::Unreachable => 1,
        LeafOutcome::Ran { status, out } if *status == 1 => *out,
        LeafOutcome::Ran { .. } => 0,
        LeafOutcome::InnerCodeEmpty => 0,
    }
}

/// boolexpr 对象域供给面（叶调码经此入域；`Err`＝结构化停——引擎无此态）。
pub trait ExprRealm {
    /// 句柄→对象节点；空句柄／不可达／非 `bExp` 族＝`None`（即「空子式」）。
    fn boolexpr_node(&self, handle: i32) -> Option<ExprNode>;
    /// 叶求值（Z5 门序与调码体的域内等价）。
    fn eval_leaf(&mut self, code: u32) -> Result<LeafOutcome, EvalBlocked>;
    /// 叶请求（续体形求值机 [`machine::ExprMachine`] 用）：`Ok(None)`＝叶须由调用方
    /// 同步嵌套调 VM、机器挂起（结局经机器 `resume` 回填）；`Ok(Some)`＝即时取值；
    /// `Err`＝结构化停。缺省＝委派 `eval_leaf`（即时形——既有 realm 零改）。
    fn leaf_request(&mut self, code: u32) -> Result<Option<LeafOutcome>, EvalBlocked> {
        self.eval_leaf(code).map(Some)
    }
}

/// 条件表删除事件（增补Z-2 C10 删自身向的产品承载，2026-12-06）：引擎=包装节点
/// 三清〔{+0,+4,+8}〕⇒走查沿 +4 读空终止；产品条件表=内层句柄 `Vec`（无节点
/// 对象——伴生面「无产品对象」见消费注记Z-3），事件以「删除位下标／整表清」
/// 承载，由折算环取走判终止。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CondRemoval {
    /// 删除时该内层项在条件表中的下标（TriggerRemoveCondition 删首个同内层项
    /// ——产品已知简化：同一 boolexpr 重复入表时引擎按包装节点删、产品按首个
    /// 同内层项删，可观测面登记不改）。
    pub pos: usize,
    /// 整表清（TriggerClearConditions——引擎链头复原空表自环）。
    pub clear: bool,
}

/// vt+0x78 槽 30 求值（Z2 六求值体逐句）：子式递归 `eval(子)`，子式值按非零
/// 取真，EAX 恒 0/1。
///
/// - And：左子式空→0；`eval(左)==0`→0（**右不调**）；右子式空→0；`eval(右)==0`
///   →0；否则 1。
/// - Or：左子式非空且 `eval(左)!=0`→1（**右不调**）；右子式空→0；`eval(右)!=0`
///   →1；否则 0。
/// - Not：子式空→**0**；`eval(子)!=0`→0；否则 1。
/// - Expr／BinaryOp：1。Filter：[`leaf_value`]。
pub fn eval_expr<R: ExprRealm + ?Sized>(realm: &mut R, handle: i32) -> Result<i32, EvalBlocked> {
    match realm.boolexpr_node(handle) {
        None => Ok(0),
        Some(ExprNode::Base) => Ok(1),
        Some(ExprNode::Filter { code }) => Ok(leaf_value(&realm.eval_leaf(code)?)),
        Some(ExprNode::And { left, right }) => {
            let l = eval_expr(realm, left)?;
            if l == 0 {
                return Ok(0);
            }
            let r = eval_expr(realm, right)?;
            Ok(i32::from(r != 0))
        }
        Some(ExprNode::Or { left, right }) => {
            if left != NIL {
                let l = eval_expr(realm, left)?;
                if l != 0 {
                    return Ok(1);
                }
            }
            let r = eval_expr(realm, right)?;
            Ok(i32::from(r != 0))
        }
        Some(ExprNode::Not { child }) => {
            if child == NIL {
                return Ok(0);
            }
            let c = eval_expr(realm, child)?;
            Ok(i32::from(c == 0))
        }
    }
}

/// setter FUN_6f1e7590 的 is-a `bExp` 门（C1／E8）：两实参各经门，非 `bExp` 族
/// 按空处理（引用计数换手不建模——见档头）。`Not` 单子式同门（Z7 建式）。
pub fn setter_args<R: ExprRealm + ?Sized>(realm: &R, a: i32, b: i32) -> (i32, i32) {
    let gate = |h: i32| {
        if realm.boolexpr_node(h).is_some() {
            h
        } else {
            NIL
        }
    };
    (gate(a), gate(b))
}

/// `andMode ⟺ kind∈{2,6}`（折算环首读：==6 置旗，否则再读 ==2 置旗）。
pub fn and_mode(fold_kind: i32) -> bool {
    fold_kind == 6 || fold_kind == 2
}

/// 触发器 `this` 域供给面（折算环／聚合器／入口体的字段读写；字段偏移＝引擎
/// 触发器对象布局，方法名带偏移后缀）。
pub trait TriggerRealm: ExprRealm {
    /// `[this+0x58]` 求值计数（fire／TriggerExecute 各 ++；==1 兼作首评估旗）。
    fn eval_count_058(&self) -> u32;
    fn set_eval_count_058(&mut self, v: u32);
    /// `[this+0x5c]` 执行计数（聚合器真后 ++）。
    fn exec_count_05c(&self) -> u32;
    fn set_exec_count_05c(&mut self, v: u32);
    /// `[this+0x74]` 上次折算裸值（聚合器全路径写回）。
    fn last_result_074(&self) -> i32;
    fn set_last_result_074(&mut self, v: i32);
    /// 折算／聚合 kind（`[this+0x48]` IntMini#1 读值＝域对象表项 0 的 `[+0x78]`）。
    fn fold_kind(&self) -> i32;
    /// fire 门 kind（`[this+0x64]` IntMini#2 读值＝域对象表项 1 的 `[+0x78]`）。
    fn gate_kind_064(&self) -> i32;
    /// 条件链第 `index` 项包装的内层 boolexpr（**活读**——引擎沿链活走）：
    /// `None`＝链尾；`Some(NIL)`＝包装空或包装 +0x24 空。
    fn cond_inner(&self, index: usize) -> Option<i32>;
    /// 条件表删除事件取走（本 realm 绑定触发器、自上次取走以来按发生序；
    /// 增补Z-2 C10 删自身向——折算环据此判「刚求值的条件被删／整表清 ⇒ 走查
    /// 终止」，引擎=节点三清沿 +4 读空〔F3.remself/clear〕）。缺省＝无事件
    /// （纯核 arena 零改）。
    fn take_cond_removals(&mut self) -> Vec<CondRemoval> {
        Vec::new()
    }
}

/// 折算环 FUN_6f278bb0（C4／Z3）：自最旧节点起沿 `+4` 逐条件（＝入表序），
/// `r=真值(eval(内层))`、包装空或内层空计 0；AND 累计与 OR 累计**并行、跨条件
/// 全量求值无短路**；返回 `andMode ? AND 累计 : OR 累计`；空表 `andMode`→真。
///
/// **活走查**（增补Z-2 C10／Z-2§2 F3，2026-12-06 消费）：臂内头插即入走查、
/// 删未访即跳（其后顺延）、**删自身／整表清即终止**（引擎=节点三清沿 +4 读空；
/// 结果＝已走部分的累计）——删除事件经 [`TriggerRealm::take_cond_removals`]。
pub fn fold<R: TriggerRealm + ?Sized>(realm: &mut R) -> Result<bool, EvalBlocked> {
    let and_mode = and_mode(realm.fold_kind());
    let mut and_acc = true;
    let mut or_acc = false;
    let mut index = 0;
    while let Some(inner) = realm.cond_inner(index) {
        // 本条件求值窗前清残留（上一走查中断的未取事件不越窗——每迭代窗独立）。
        realm.take_cond_removals();
        let r = if inner == NIL {
            false
        } else {
            eval_expr(realm, inner)? != 0
        };
        // 折算先于终止判定（引擎环序：eval→折算→沿 +4 前进——被删条件自身的
        // 值计入已走累计）。
        and_acc = and_acc && r;
        or_acc = or_acc || r;
        // 删自身／整表清＝走查终止（引擎=节点三清沿 +4 读空——F3.remself/clear）：
        // 本下标元素被删或整表清 ⇒ 本轮累计即结果（后继条件不再走）。
        if realm
            .take_cond_removals()
            .iter()
            .any(|rm| rm.clear || rm.pos == index)
        {
            break;
        }
        index += 1;
    }
    Ok(if and_mode { and_acc } else { or_acc })
}

/// 聚合器七路表结果（EAX＝评估位；新 `last`＝裸值——每路皆写回）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AggResult {
    pub eax: i32,
    pub last: i32,
}

/// 聚合器七路表（C5／Z4；跳表 0x6f279210）：`first=(evalCount==1)`、
/// `changed=(last!=raw)`。
pub fn aggregate_table(fold_kind: i32, first: bool, last: i32, raw: i32) -> AggResult {
    let changed = last != raw;
    let eax = match fold_kind {
        0 | 2 => raw,
        1 => i32::from(raw == 0),
        3 => i32::from(!first && changed),
        4 | 6 => i32::from(raw != 0 && (first || last == 0)),
        5 => i32::from(raw == 0 && (first || last != 0)),
        _ => 0,
    };
    AggResult { eax, last: raw }
}

/// 聚合器 FUN_6f279170（C5／Z4）：`raw=折算环(this)`→`first=([this+0x58]==1)`→
/// `last=[this+0x74]`→`kind`→七路表→**全路径写回** `last=raw`。读序同引擎
/// （`first`／`last` 在折算环返回后读——条件函数内的重入写对此可见）。
pub fn aggregate<R: TriggerRealm + ?Sized>(realm: &mut R) -> Result<i32, EvalBlocked> {
    let raw = i32::from(fold(realm)?);
    let first = realm.eval_count_058() == 1;
    let last = realm.last_result_074();
    let agg = aggregate_table(realm.fold_kind(), first, last, raw);
    realm.set_last_result_074(agg.last);
    Ok(agg.eax)
}

/// TriggerEvaluate 体 FUN_6f2798b0（C6）：压槽 2→聚合器→弹槽 2；**不增计数**。
/// 槽 2 的压／弹属调用域（VM 槽栈对象）——由 realm 宿主承载，本函数只走聚合器。
pub fn evaluate<R: TriggerRealm + ?Sized>(realm: &mut R) -> Result<i32, EvalBlocked> {
    aggregate(realm)
}

/// TriggerExecute 体 FUN_6f279d30（C6）：压槽 2→`[0x58]++`→`[0x5c]++`→动作环；
/// **全程不调折算环／聚合器**（动作环的执行面由调用域承载）。
pub fn execute<R: TriggerRealm + ?Sized>(realm: &mut R) {
    realm.set_eval_count_058(realm.eval_count_058().wrapping_add(1));
    realm.set_exec_count_05c(realm.exec_count_05c().wrapping_add(1));
}

/// 点火结果（`gate_open`＝fire 门 kind≠0；`run`＝聚合器真、执行计数已 ++）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FireResult {
    pub gate_open: bool,
    pub run: bool,
}

/// 点火体 FUN_6f27c020（C6，事件路径）：`[0x58]++`→`kind([this+0x64])==0` 即返
/// （不评条件、不进动作环）→聚合器≠0→`[0x5c]++`→动作环(0)。
pub fn fire<R: TriggerRealm + ?Sized>(realm: &mut R) -> Result<FireResult, EvalBlocked> {
    realm.set_eval_count_058(realm.eval_count_058().wrapping_add(1));
    if realm.gate_kind_064() == 0 {
        return Ok(FireResult {
            gate_open: false,
            run: false,
        });
    }
    let run = aggregate(realm)? != 0;
    if run {
        realm.set_exec_count_05c(realm.exec_count_05c().wrapping_add(1));
    }
    Ok(FireResult {
        gate_open: true,
        run,
    })
}

/// 触发器两枚 kind 的来源（C8／Z8 P④ 写方）：CreateTrigger 挂接时 IntMini#1
/// （折算／聚合 kind）取域对象 q **表项 0** 的 `[+0x78]`、IntMini#2（fire 门
/// kind 初值）取**表项 1**——两枚同出于域对象表，**不是逐触发器独立量**，故产品
/// 为类型级单点。表项实值属运行期域（未取）；`gate_initial` 只是建触发器时的
/// 初值——此后 fire 门逐触发器值由 IntMini#2 统计值承载（E-0327 ③
/// Enable/DisableTrigger 写域）。
///
/// **C16 勘误注记（Z-3§4，2026-12-07）**：q 解析核（`FUN_6f02f040`→
/// `FUN_6f03a290` 根单例惰建→`FUN_6f03a170` 自由链出新 q，[q+0x10]=请求
/// tag 写站、q 经 EAX 返回）真体三跑对拍＝**无类型级缓存**（同 tag 两跑两
/// 枚 q、推回自由链后复用——emu H3.qcache）——消费注记Z C8「若 q 按类型
/// 缓存，则全部 CTriggerWar3 实例共用同一对 kind 值」的前提条件**不成立，
/// 该读法作废**。产品类型级单点建模**保留不变**（登记非行为改判）：引擎面
/// ＝kind 对随 q 实例走（逐解析新分配、自由链复用）、q 表项值域仍属沿留①
/// 运行期配方。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TriggerKindSource {
    /// 域对象 q 表项 0 的 `[+0x78]`（折算／聚合 kind）。
    pub fold_kind: i32,
    /// 域对象 q 表项 1 的 `[+0x78]`（fire 门 kind 初值）。
    pub gate_initial: i32,
}

impl TriggerKindSource {
    /// 建模锚（E-0269 §4 消费桥，analyst-inference）：新触发器折算 kind∈{2,6}
    /// （零条件＝AND 折算＝真）、fire 门 kind≠0。实值落档前沿用；取值＝挂接链
    /// 探针的标定向量「表项 0/1＝2/2」（E-0211 增补Z E10 首向量），非实值。
    pub const MODEL_ANCHOR: TriggerKindSource = TriggerKindSource {
        fold_kind: 2,
        gate_initial: 2,
    };
}

/// 缺省＝建模锚（宿主缺省构造即取类型级来源，与 [`crate::script_runtime::
/// trigger_host::TriggerHost::new`] 同值；表项实值运行期未取——非「0 即缺省」）。
impl Default for TriggerKindSource {
    fn default() -> Self {
        Self::MODEL_ANCHOR
    }
}
