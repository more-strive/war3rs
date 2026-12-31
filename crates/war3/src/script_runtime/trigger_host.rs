//! 触发器对象域宿主（E-0211 增补M 消费，2026-11-14；增补Z 消费 2026-12-05——
//! 体级锚随项注记）。
//!
//! **证据面**（`evidence/summaries/e0211m-trigger.txt`+面2 既有 raw；boolexpr 面＝
//! `docs/evidence/e0211.md` 增补Z＋`evidence/summaries/e0211-boolexpr-{static,emu}.txt`）：
//! - **CreateTrigger**＝FUN_6f1deda0：类型门（FUN_6f038b20）→会话+0x54 生成器
//!   引用→借出事件处理器 `FUN_6f0307e0`（kind 2）经**生成器槽 0**取新 CTriggerWar3
//!   实例→**挂接体 `FUN_6f038110(实例, 域对象 q)`→槽 9 `FUN_6f278b10`：两枚 kind
//!   单元取 q 表项 0／1**（勘误候选 13：槽 7＝tag getter，非创建槽）→引用计数
//!   ++→FUN_6f2651d0(handle,0) 句柄注册→返回句柄。句柄值=对象身份
//!   （GetHandleId 恒等——面2 定案）。
//! - **Condition(code)**＝FUN_6f1db5c0：vm->FUN_6f266f90(code) 取 **'+flt' 实例
//!   （CFilterFunc 叶——勘误候选 13：原注「槽 7 建 CTriggerCondition 包装」读反；
//!   tcnd 包装只在 TriggerAddCondition 出现）**→is-a 校验→引用计数++→句柄
//!   登记。`Filter(code)`＝FUN_6f1e0720 同一调用序列（Z5）——桥侧经
//!   [`TriggerHost::attach_boolexpr`] 同建叶。
//! - **And/Or/Not**＝FUN_6f1da700/6f1f17a0/6f1f1600：借出建 boolexpr 节点→**双子式
//!   经 setter FUN_6f1e7590（And/Or）／单子式内联写 +0x24（Not）：实参须 is-a
//!   'bExp' 否则按空**（C1／E8）→注册。
//! - **TriggerAddCondition**＝FUN_6f1f9050：FUN_6f1cec10 句柄→对象→**FUN_6f278820
//!   恒建 tcnd 包装并头插入表（c 为 null 亦然）；`[包装+0x24]`＝c 当且仅当 c is-a
//!   'bExp'，否则 0**→注册 triggercondition 句柄。tcnd 包装不在 'bExp' 族内——
//!   再入式即被置空（勘误候选 15）。
//! - **TriggerAddAction**＝FUN_6f1f9010：对象取→FUN_6f278690(code) 包
//!   CTriggerAction→注册 triggeraction 句柄。
//! - **TriggerExecute**＝FUN_6f1f9100→**FUN_6f279d30(0)：压槽 2→+0x58/+0x5c
//!   计数++→动作环 FUN_6f279d80(0)**——**全程不调折算环／聚合器**（E9：条件叶
//!   未被调用、[+0x74] 不动；「TriggerExecute 前置条件」不存在——Z7）。
//!   动作环：走 param_1+8 链表逐节点→TriggerActionNode 分配（15 参槽编组
//!   FUN_6f27a3f0）→**动作对象虚调槽 7=同步执行 JASS 函数**；返回值不收集
//!   （动作为 takes nothing returns nothing）。
//!   **TriggerExecuteWait**（0x6f1f9120）同链仅 wait 位参 0→1——位参经
//!   FUN_6f279d80 透传落 [会话+0x6c]（6f27a5e0 首段体证）；消费方
//!   FUN_6f27a190 未逐=沿留，产品面与 TriggerExecute 同体。
//! - **TriggerEvaluate**（FUN_6f1f90e0：null→EAX=0；尾跳 FUN_6f2798b0：压槽 2→
//!   聚合器→弹槽 2，**不增 [this+0x58]**）：聚合器＝折算环 FUN_6f278bb0（C4）+七路
//!   表 FUN_6f279170（C5）——经 [`crate::world_runtime::boolexpr`] **真执行**；
//!   boolexpr 子树求值体（vt+0x78 槽 30）已闭（增补Z）。
//!   **叶（CFilterFunc）求值须同步调 JASS 条件函数**：本宿主层无 VM 在场——
//!   带叶条件＝结构化停；域层（VM 外 fire）由 `tick_exec` 的 realm 同步调码；
//!   native 臂内（VM 在场）经桥边界续体通道同步调码并压弹槽 2（
//!   `crate::script_runtime::tick_exec::native::nested`——E-0211 增补Z 未接项
//!   U1／U4 闭合，2026-12-05）。`Condition(null)`／`Filter(null)` 空码叶＝
//!   `InnerCodeEmpty` 计 0（偏差①）、不调 VM、非结构化停（增补Z-2 U2 定谳
//!   ＋C9 消费，2026-12-06；旧注「FUN_6f266f90 沿留⑤不选边＝结构化停」作废）。
//! - **kind 来源（C8）**：折算／聚合 kind（`[this+0x48]` IntMini#1）与 fire 门
//!   kind（`[this+0x64]` IntMini#2）在 CreateTrigger 挂接时取自域对象 q 表项 0／1
//!   的 `[+0x78]`——**非逐触发器独立量**（勘误候选 14：单元所指＝域对象表项
//!   整数对象，非 boolexpr 算子码；候选 17：原 `set_eval_kinds` 逐触发器写面
//!   撤销）。产品＝类型级 [`TriggerKindSource`]；实值运行期未取，沿用建模锚
//!   「零条件＝AND 折算＝真／fire 门 kind≠0」（E-0269 §4）。fire 门逐触发器值
//!   另由 IntMini#2 统计值承载（E-0327 ③ Enable/DisableTrigger 写域——
//!   [`TriggerHost::set_gate_stat_064`]，非 kind 输入面）。
//! - **折算环遍历序＝入表序**（勘误候选 16：原注「折算可交换故语义无差」理由
//!   不成立——Z3／E4b 先加先评，条件函数副作用可观察）；`conditions` 下标序即
//!   入表序。
//! - **TriggerClearActions**（`0x6f1f90a0`→`FUN_6f278dc0`；E-0245 增补
//!   JGAP-EV Q2 消费，2026-12-07）：壳体＝`FUN_6f1d1410` 解析门，null/类型
//!   不符→静默 void；命中→尾跳清动作链核，循环摘 `[trig+0x44]` 链头（节点
//!   `{+0,+4=ptr-diff 编码双链,+8=引用计数载荷}`，载荷 rc→0 调 `vt[0]` 析构、
//!   节点经 `0x6f1205ce` 释放），链头空即退出——**只清动作链**，条件链
//!   （`+0x34`）／事件注册环（`+0x2c`）／计数与裸值（`+0x58/+0x5c/+0x60/+0x74`）
//!   不动（三联族分立：`8dc0`=动作、`8e90`=条件、`8f70`=事件）。产品＝drain
//!   `actions`（[`TriggerHost::clear_trigger_actions`]），包装句柄同步见
//!   `player_trig_geom_natives::sync_legacy_clear_actions`。
//!   **已入 VM 队列的动作不受清链影响**（`TriggerExecute` 调用时快照进
//!   `pending`）；引擎侧执行环与 `+0x44` 链的引用关系未取证（未决 U-2，见
//!   `docs/evidence/e0245.md` 消费注记）。
//! - **DestroyTrigger**（`0x6f1df7d0`；E-0245 增补 JGAP-EV Q2＋E-0292 定谳消费，
//!   2026-12-07）：壳体＝`FUN_6f1d1410` 解析门，null/类型不符→静默 void（EAX=0，
//!   emu E3）；命中→尾跳 `[vt+0x5c]`（槽23 共享体 `0x6f0385d0`——CTriggerWar3/
//!   CGroup 继承直读，emu E4）→PrRelation 真体 `0x6f10a830`：`[桶+0x20]==0` 幂等门
//!   →构造 `CSiRequest<VPrRelation>`→桶+0x20=请求。**引擎无立即表清/句柄除名/
//!   排程取消**（清表原语三联分立；真回收=请求泵，E-0292 未决① 沿留）——产品=
//!   一次性旗标（[`TrigObj::Trigger::destroy_requested`]，幂等静默），与
//!   DestroyTimer/DestroyGroup 同形。`TriggerClearActions` 清链仍走独立路径
//!   （见上条）。
//! - **明确不支持**：事件注册族（TriggerRegisterXxx
//!   ——**增补P M② 已闭注册族+分发站链，消费=`crate::script_runtime::trigger_events`**；
//!   源侧 walker=E-0231 增补Q 定谳 FUN_6f0370f0，执行链接线=
//!   `crate::script_runtime::tick_exec`）。
//!
//! 产品模型：句柄=i32 单调 id（自 0x1000 起——引擎句柄=对象指针位型，
//! 产品=不透明身份；GetHandleId 恒等语义下自洽）；动作存**进入字**
//! （u32——0x0f 函数引用槽值）；TriggerExecute 把动作进入字按添加序推入
//! `pending`，由 [`crate::script_runtime::stream_vm`] 的 0x15 重入排空
//! 协议（[`crate::script_runtime::stream_vm::NativeBridge::take_reentrant_calls`]）
//! 同步执行。

use std::collections::BTreeMap;

use crate::script_runtime::stream_vm::Slot;
use crate::world_runtime::boolexpr::{
    self, EvalBlocked, ExprNode, ExprRealm, LeafOutcome, TriggerKindSource, TriggerRealm, NIL,
};

/// 条件评估结构化停（锚=证据位；与 `world_runtime::boolexpr::EvalBlocked` 同型）。
pub type EvalUnsupported = EvalBlocked;

/// 评估链锚（E-0211 增补P M①；与 `world_runtime::boolexpr::va` 同值——本模块内聚）。
pub mod va {
    use crate::world_runtime::boolexpr::va;
    /// 折算环 `FUN_6f278bb0`（遍历＝入表序；AND/OR 并行折、跨条件无短路）。
    pub const FN_EVAL_LOOP: u32 = va::FN_EVAL_LOOP;
    /// 聚合器 `FUN_6f279170`（七槽跳表 0x6f279210）。
    pub const FN_EVAL_AGGREGATOR: u32 = va::FN_EVAL_AGGREGATOR;
    /// 点火体 `FUN_6f27c020`（计数→kind 门→评估→TEST→动作环）。
    pub const FN_FIRE: u32 = va::FN_FIRE;
}

/// 句柄起点（0..0x1000 保留给槽号域——产品面区分面，引擎无此约束）。
const HANDLE_BASE: i32 = 0x1000;

/// 触发器域 native 未闭合面（结构化拒绝——锚=证据位）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TriggerUnsupported {
    pub what: &'static str,
    pub anchor: u32,
}

/// 带叶条件的结构化停拒因：叶须同步执行 JASS 条件函数而调用域无 VM 在场
/// （宿主层／直调桥）。VM 在场的 native 臂内另以本拒因为**续体挂起载体**
/// （站登记请求后返回同形拒因，桥边界续体通道吸收——`tick_exec::native::nested`）；
/// 文本沿旧（直调面测试锚）。
pub const LEAF_NEEDS_VM: &str = "boolexpr 叶须同步执行 JASS 条件函数——native 臂内同步嵌套 \
     VM 调用在库重入协议不足（E-0211 增补Z C2；未接项 U1）";

/// （已删）`LEAF_NULL_CODE` 拒因——增补Z-2 定谳后成死码删除（2026-12-06）：U2
/// 定谳＝`Condition(null)`/`Filter(null)` 建**非空**叶（解析核 code==0 无零特判，
/// F1.null），空码叶求值＝调码体见内层码空直返 1 不写出参（Z-2§1 F2——叶值＝
/// 未初始化栈残留面，非恒真/恒假）。产品沿消费注记Z 有意偏差①**计 0**、不调 VM、
/// 非结构化停——见 [`LeafOutcome::InnerCodeEmpty`] 消费面（C9）。

/// code→CFilterFunc 解析核（`Condition`／`Filter` 两原生共用；Z-2§1 逐句在档——
/// 哈希键=code 直查无零特判〔F1.null〕、缓存命中恒等返回〔F1.cache〕、装码换手
/// 旧引用只减一〔F1.seth/oldkeep〕。产品按调用新建句柄、无按 code 缓存——
/// F1.cache/seth/oldkeep＝已取证未消费（消费注记Z-3 登记））。证据锚保留
/// （va-anchor 纪律；拒因消费面撤出后暂无读数站）。
#[allow(dead_code)]
const FN_CODE_RESOLVE: u32 = 0x6f26_6f90;

/// boolexpr 树读面（C1 对象模型的句柄形：叶＝`Condition(code)`／`Filter(code)` 的
/// 进入字；And/Or/Not 子式句柄——空子式＝0）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoolExpr {
    /// 叶＝JASS 条件函数进入字（CFilterFunc 的 code 引用所指）。
    Leaf(u32),
    And(i32, i32),
    Or(i32, i32),
    Not(i32),
}

/// 域对象。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrigObj {
    Trigger {
        /// 条件表：tcnd 包装的内层 boolexpr 句柄（**入表序＝AddCondition 调用序＝
        /// 折算遍历序**；包装空／内层被置空＝0，按假计）。包装句柄另见
        /// E-0327 的 `condition_wrappers`。
        conditions: Vec<i32>,
        /// 已挂动作进入字（添加序——动作环执行序；**插入位未证**：挂接体
        /// FUN_6f278690 未取，走序（节点+4=next）闭——产品=添加序承载）。
        actions: Vec<u32>,
        /// `[trig+0x20]` 使能旗标（==0 各门放行；E-0211 增补P M⑤ 字段表；
        /// 写方未在档——默认 0=启用）。
        flag_020: i32,
        /// `[trig+0x64]` IntMini#2 统计值＝fire 门 kind 读值（FUN_6f039860 经句柄
        /// 解析被指对象的 `[+0x78]`——所指＝域对象 q 表项 1 的整数对象，非
        /// boolexpr 算子码〔勘误候选 14〕）。建触发器时取
        /// [`TriggerKindSource::gate_initial`]（挂接链，C8）；此后逐触发器写方＝
        /// E-0327 ③ `EnableTrigger`(push 1)／`DisableTrigger`(push 0)。
        gate_kind_064: u8,
        /// `[trig+0x58]` 求值计数（fire 体／TriggerExecute ++；==1 兼作首评估旗）。
        eval_count_058: u32,
        /// `[trig+0x5c]` 执行计数（聚合器真后 ++）。
        exec_count_05c: u32,
        /// `[trig+0x60]` 待决/等待计数（特例键 0x80274 递减 clamp≥0）。
        pending_060: i32,
        /// `[trig+0x74]` 上次折算裸值（聚合器全路径写回——M①／Z4）。
        last_result_074: i32,
        /// DestroyTrigger 请求登记位（E-0245 增补 JGAP-EV Q2＋E-0292 定谳）：
        /// 解析门命中→尾跳槽23（CTriggerWar3 继承 `0x6f0385d0`）→真体
        /// `0x6f10a830` 对代理桶登记一次性 `CSiRequest<VPrRelation>`（幂等门=
        /// 桶+0x20；重复 Destroy 静默）。**引擎无立即表清/句柄除名**（真回收=
        /// 请求泵，E-0292 未决① 沿留）——产品=一次性旗标（幂等静默），与
        /// DestroyTimer/DestroyGroup 同形；运行态会话状态，save/restore 六字段
        /// wire 无此槽（E-0211 存档域体级序）＝不建模持久化。
        destroy_requested: bool,
    },
    BoolExpr(BoolExpr),
    /// triggercondition／triggeraction 包装句柄（AddCondition/AddAction 的
    /// 返回值——引擎各自注册新句柄；产品=包装既有对象；内层 0＝包装 `+0x24`
    /// 被置空〔实参非 `bExp` 族／null〕）。
    Wrapper(i32),
}

/// TriggerExecute／臂内 fire 入队的动作条目（进入字＋所属触发器——重入排空逐条
/// 围栏的槽 2 窗口目标；`trigger==0`＝无窗）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingAction {
    pub entry: u32,
    pub trigger: i32,
}

/// 触发器对象域宿主（产品面纯模型——句柄注册表+boolexpr 树+动作队列）。
#[derive(Debug, Default)]
pub struct TriggerHost {
    objects: BTreeMap<i32, TrigObj>,
    next_handle: i32,
    /// TriggerExecute 推入的动作（添加序；由桥的 `take_reentrant_calls` 全量取走
    /// ＝嵌套动作环）——条目携所属触发器：0x15 排空逐条围栏据此界定 ctx 槽 2 窗口
    /// （C6／Z7：压槽 2→动作环→弹槽 2；E-0211 增补Z 未接项 U4 闭合）。
    pending: Vec<PendingAction>,
    /// fire 通路动作环（分发站点火 [`Self::push_actions_for_fire`] 压入、
    /// [`Self::pop_pending_action_entry`] 逐条弹出）。**与 `pending` 分队**
    /// （刀16 勘正）：引擎=每触发器独立动作链表，各动作环调用
    /// （FUN_6f27a5e0）走自己的链——fire 环与 TriggerExecute 嵌套环分立；
    /// 单队列会让嵌套环的 0x15 尾排空**误吞外层 fire 环的余留动作**。
    ring: Vec<u32>,
    /// 战斗事件通知池（P2 战斗基础刀面——Pending 承载，见 [`BattleEventNotice`]）。
    battle_notices: Vec<BattleEventNotice>,
    /// 两枚 kind 的类型级来源（C8：CreateTrigger 挂接时取域对象 q 表项 0／1——
    /// 非逐触发器量）。
    kinds: TriggerKindSource,
    /// 条件表删除事件日志（按触发器；增补Z-2 C10 删自身向——TriggerRemoveCondition/
    /// TriggerClearConditions 记录、折算环走查方取走判「删自身／整表清＝终止」，
    /// 见 [`crate::world_runtime::boolexpr::CondRemoval`]）。
    cond_removals: BTreeMap<i32, Vec<boolexpr::CondRemoval>>,
}

/// 战斗事件通知（P2 战斗基础刀面 2026-11-16）。
///
/// **模型边界**：引擎侧死亡/伤害事件的**源侧 walker 未取证**（E-0231 未决①
/// ——世界模拟本体未开；TriggerRegisterDeathEvent/TriggerRegisterUnitEvent
/// 注册族与分发站体已证=E-0211 增补P M①②）。因此战斗事件**不自动点火**
/// 触发器：本结构=战斗域（`tick_consumers::BattlePendingEvent`）到触发器域
/// 的 Pending 通知，消费方（宿主/测试/后续窗口）以显式键经
/// `trigger_events::dispatch` 驱动（键算术/分发机制=已证面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BattleEventNotice {
    /// 来源战斗 journal seq（对账单一源）。
    pub journal_seq: u32,
    /// 事件种类名（Damaged/Death/Removed——模型面命名，不携带引擎键）。
    pub kind: &'static str,
    /// 实体（EntityId 整值透传）。
    pub entity: u32,
    /// 攻击者（None=无）。
    pub source: Option<u32>,
    /// 伤害量（仅 Damaged）。
    pub amount: Option<f32>,
}

/// 叶读数（宿主层叶求值的读数供给面——无 VM 在场时以显式值代替调码；产品
/// 运行路径不设，带叶即结构化停）。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct LeafReadings {
    /// 叶进入字→出参原值（状态码视为 1）。
    pub values: BTreeMap<u32, i32>,
    /// 叶调用轨迹（进入字，按调用序）。
    pub trace: Vec<u32>,
}

impl LeafReadings {
    pub fn new(pairs: &[(u32, i32)]) -> Self {
        LeafReadings {
            values: pairs.iter().copied().collect(),
            trace: Vec::new(),
        }
    }
}

/// 触发器 `this` 域访问面（分发站对宿主的门读数与动作环推入）。
pub trait HostAccess {
    fn host(&mut self) -> &mut TriggerHost;
    fn trigger(&self) -> i32;
}

/// 宿主层触发器 realm（[`TriggerRealm`] 的 `TriggerHost` 适配：叶无 VM 可调——
/// 结构化停；`leaf_readings` 可选读数供给）。
pub struct HostRealm<'a> {
    host: &'a mut TriggerHost,
    trigger: i32,
    /// 叶读数供给（`None`＝带叶即结构化停）。
    pub leaf_readings: Option<LeafReadings>,
}

impl<'a> HostRealm<'a> {
    pub fn new(host: &'a mut TriggerHost, trigger: i32) -> Self {
        HostRealm {
            host,
            trigger,
            leaf_readings: None,
        }
    }
}

impl HostAccess for HostRealm<'_> {
    fn host(&mut self) -> &mut TriggerHost {
        self.host
    }

    fn trigger(&self) -> i32 {
        self.trigger
    }
}

impl ExprRealm for HostRealm<'_> {
    fn boolexpr_node(&self, handle: i32) -> Option<ExprNode> {
        self.host.boolexpr_node(handle)
    }

    fn eval_leaf(&mut self, code: u32) -> Result<LeafOutcome, EvalBlocked> {
        // 空码叶（C9／Z-2§1）：引擎调码体见内层码空直返 1 不写出参——无 VM 调用、
        // 叶值＝残留面；产品偏差①计 0（读数注入面对空码不记调用——引擎无调用）。
        if code == 0 {
            return Ok(LeafOutcome::InnerCodeEmpty);
        }
        match &mut self.leaf_readings {
            Some(readings) => {
                readings.trace.push(code);
                Ok(LeafOutcome::Ran {
                    status: 1,
                    out: readings.values.get(&code).copied().unwrap_or(0),
                })
            }
            None => Err(TriggerHost::leaf_blocked()),
        }
    }
}

impl TriggerRealm for HostRealm<'_> {
    fn eval_count_058(&self) -> u32 {
        self.host.trigger_eval_count(self.trigger)
    }

    fn set_eval_count_058(&mut self, v: u32) {
        self.host.set_trigger_eval_count(self.trigger, v);
    }

    fn exec_count_05c(&self) -> u32 {
        self.host.trigger_exec_count(self.trigger)
    }

    fn set_exec_count_05c(&mut self, v: u32) {
        self.host.set_trigger_exec_count(self.trigger, v);
    }

    fn last_result_074(&self) -> i32 {
        self.host.trigger_last_result(self.trigger)
    }

    fn set_last_result_074(&mut self, v: i32) {
        self.host.set_trigger_last_result(self.trigger, v);
    }

    fn fold_kind(&self) -> i32 {
        self.host.kinds.fold_kind
    }

    fn gate_kind_064(&self) -> i32 {
        self.host.trigger_gate_kind(self.trigger)
    }

    fn cond_inner(&self, index: usize) -> Option<i32> {
        self.host.trigger_cond_inner(self.trigger, index)
    }

    fn take_cond_removals(&mut self) -> Vec<boolexpr::CondRemoval> {
        self.host.take_trigger_cond_removals(self.trigger)
    }
}

/// 宿主本体的对象域面（供建式 setter 的 is-a 门复用；宿主直接求叶恒结构化停）。
impl ExprRealm for TriggerHost {
    fn boolexpr_node(&self, handle: i32) -> Option<ExprNode> {
        match self.objects.get(&handle)? {
            TrigObj::BoolExpr(BoolExpr::Leaf(code)) => Some(ExprNode::Filter { code: *code }),
            TrigObj::BoolExpr(BoolExpr::And(left, right)) => Some(ExprNode::And {
                left: *left,
                right: *right,
            }),
            TrigObj::BoolExpr(BoolExpr::Or(left, right)) => Some(ExprNode::Or {
                left: *left,
                right: *right,
            }),
            TrigObj::BoolExpr(BoolExpr::Not(child)) => Some(ExprNode::Not { child: *child }),
            _ => None,
        }
    }

    fn eval_leaf(&mut self, code: u32) -> Result<LeafOutcome, EvalBlocked> {
        if code == 0 {
            return Ok(LeafOutcome::InnerCodeEmpty);
        }
        Err(Self::leaf_blocked())
    }
}

impl TriggerHost {
    pub fn new() -> Self {
        TriggerHost {
            objects: BTreeMap::new(),
            next_handle: HANDLE_BASE,
            pending: Vec::new(),
            ring: Vec::new(),
            battle_notices: Vec::new(),
            kinds: TriggerKindSource::MODEL_ANCHOR,
            cond_removals: BTreeMap::new(),
        }
    }

    /// 宿主层叶结构化停（非零码无 VM 可调——U1；锚=证据位）。`code==0` 空码叶
    /// 不再经此（Z-2§1 定谳：调码体直返 1 不写出参、无 VM 调用——各 realm 的
    /// `eval_leaf` 对空码直返 [`LeafOutcome::InnerCodeEmpty`]，偏差①计 0；C9）。
    pub(crate) fn leaf_blocked() -> EvalBlocked {
        EvalBlocked {
            what: LEAF_NEEDS_VM,
            anchor: boolexpr::va::FN_FILTER_EVAL,
        }
    }

    /// 压入战斗事件通知（Pending 承载——不触发任何 dispatch）。
    pub fn push_battle_notice(&mut self, notice: BattleEventNotice) {
        self.battle_notices.push(notice);
    }

    /// 取走全部战斗事件通知（顺序=压入序；消费方决定后续 dispatch）。
    pub fn take_battle_notices(&mut self) -> Vec<BattleEventNotice> {
        std::mem::take(&mut self.battle_notices)
    }

    /// 未消费通知数（审计面）。
    pub fn battle_notice_count(&self) -> usize {
        self.battle_notices.len()
    }

    /// 两枚 kind 的类型级来源（C8）。
    pub fn kind_source(&self) -> TriggerKindSource {
        self.kinds
    }

    /// 改写类型级 kind 来源（C8 输入面单点——此后**新建**触发器取初值；已建触发器
    /// 的 fire 门统计值不受影响）。
    pub fn set_kind_source(&mut self, source: TriggerKindSource) {
        self.kinds = source;
    }

    /// fire 门统计值逐触发器写面（IntMini#2 单元——E-0327 ③ Enable/DisableTrigger
    /// 写域的产品显式输入；**非 kind 输入面**）。非触发器=No-op。
    pub fn set_gate_stat_064(&mut self, handle: i32, value: u8) {
        if let Some(TrigObj::Trigger { gate_kind_064, .. }) = self.trigger_of_mut(handle) {
            *gate_kind_064 = value;
        }
    }

    /// 宿主层触发器 realm（[`TriggerRealm`] 适配——分发站／入口体的 `this` 域）。
    pub fn realm(&mut self, trigger: i32) -> HostRealm<'_> {
        HostRealm::new(self, trigger)
    }

    // —— 触发器 `this` 域字段访问面（宿主层／域层两 realm 适配共用；非触发器
    //    句柄＝零值读／No-op 写）——

    pub(crate) fn trigger_eval_count(&self, handle: i32) -> u32 {
        match self.trigger_of(handle) {
            Some(TrigObj::Trigger { eval_count_058, .. }) => *eval_count_058,
            _ => 0,
        }
    }

    pub(crate) fn set_trigger_eval_count(&mut self, handle: i32, v: u32) {
        if let Some(TrigObj::Trigger { eval_count_058, .. }) = self.trigger_of_mut(handle) {
            *eval_count_058 = v;
        }
    }

    pub(crate) fn trigger_exec_count(&self, handle: i32) -> u32 {
        match self.trigger_of(handle) {
            Some(TrigObj::Trigger { exec_count_05c, .. }) => *exec_count_05c,
            _ => 0,
        }
    }

    pub(crate) fn set_trigger_exec_count(&mut self, handle: i32, v: u32) {
        if let Some(TrigObj::Trigger { exec_count_05c, .. }) = self.trigger_of_mut(handle) {
            *exec_count_05c = v;
        }
    }

    pub(crate) fn trigger_last_result(&self, handle: i32) -> i32 {
        match self.trigger_of(handle) {
            Some(TrigObj::Trigger {
                last_result_074, ..
            }) => *last_result_074,
            _ => 0,
        }
    }

    pub(crate) fn set_trigger_last_result(&mut self, handle: i32, v: i32) {
        if let Some(TrigObj::Trigger {
            last_result_074, ..
        }) = self.trigger_of_mut(handle)
        {
            *last_result_074 = v;
        }
    }

    pub(crate) fn trigger_gate_kind(&self, handle: i32) -> i32 {
        match self.trigger_of(handle) {
            Some(TrigObj::Trigger { gate_kind_064, .. }) => i32::from(*gate_kind_064),
            _ => 0,
        }
    }

    pub(crate) fn trigger_cond_inner(&self, handle: i32, index: usize) -> Option<i32> {
        match self.trigger_of(handle) {
            Some(TrigObj::Trigger { conditions, .. }) => conditions.get(index).copied(),
            _ => None,
        }
    }

    /// 条件表删除事件记录（增补Z-2 C10 删自身向——折算环走查终止判定的写入侧）。
    pub(crate) fn record_cond_removal(&mut self, handle: i32, removal: boolexpr::CondRemoval) {
        self.cond_removals.entry(handle).or_default().push(removal);
    }

    /// 条件表删除事件取走（本触发器、按发生序；走查方逐条件求值后取）。
    pub fn take_trigger_cond_removals(&mut self, handle: i32) -> Vec<boolexpr::CondRemoval> {
        self.cond_removals
            .get_mut(&handle)
            .map(std::mem::take)
            .unwrap_or_default()
    }

    /// TriggerRemoveCondition 的条件表删除半体（首个同内层项；删除位入事件日志
    /// ——Z-2§2 F3.rem 删除三清伴生面〔节点 {+0,+4,+8}／Storm 释放／包装拆接〕
    /// 无产品对象，见消费注记Z-3）。返回删除位（`None`＝未在表）。
    pub fn remove_trigger_condition(&mut self, handle: i32, expr: i32) -> Option<usize> {
        let pos = match self.trigger_mut(handle) {
            Some(TrigObj::Trigger { conditions, .. }) => {
                conditions.iter().position(|&c| c == expr)?
            }
            _ => return None,
        };
        if let Some(TrigObj::Trigger { conditions, .. }) = self.trigger_mut(handle) {
            conditions.remove(pos);
        }
        self.record_cond_removal(handle, boolexpr::CondRemoval { pos, clear: false });
        Some(pos)
    }

    /// TriggerClearConditions 的条件表清空半体（返回被清内层项；整表清事件入
    /// 日志——引擎链头复原空表自环＝走查沿 +4 读空终止，F3.clear）。
    pub fn clear_trigger_conditions(&mut self, handle: i32) -> Vec<i32> {
        let cleared = matches!(self.trigger_mut(handle), Some(TrigObj::Trigger { .. }));
        if !cleared {
            return Vec::new();
        }
        let drained = match self.trigger_mut(handle) {
            Some(TrigObj::Trigger { conditions, .. }) => std::mem::take(conditions),
            _ => unreachable!("上方 matches! 已判触发器（产品面协议错）"),
        };
        self.record_cond_removal(
            handle,
            boolexpr::CondRemoval {
                pos: 0,
                clear: true,
            },
        );
        drained
    }

    /// `TriggerClearActions` 清动作链半体（壳 `0x6f1f90a0`→核 `FUN_6f278dc0`；
    /// E-0245 增补 JGAP-EV Q2）：
    ///
    /// - 句柄无效／非触发器对象（条件包装、boolexpr、triggeraction 包装）＝
    ///   类型门拒，静默 void 且零副作用——壳 null 支 `pop ebp; ret` 同形
    ///   （`FUN_6f1d1410` 解析失败）。
    /// - 命中＝摘 `[trig+0x44]` 链全部节点（载荷引用计数释放＋节点 free），
    ///   返回被清动作进入字（添加序）。节点释放循环的逐句转录见
    ///   `evidence/summaries/jgap-ev-static.txt` §Q2／emu E5；产品以
    ///   `actions` 表承载链，drain 即「链头清空→循环退出」。
    /// - **只清动作链**：条件表、事件注册与 `+0x58/+0x5c/+0x60/+0x74` 计数
    ///   一律保留（三联族分立）。已入 `pending`/`ring` 的动作条目不动
    ///   （队列与链分立，未决 U-2）。
    pub fn clear_trigger_actions(&mut self, handle: i32) -> Option<Vec<u32>> {
        match self.trigger_of_mut(handle) {
            Some(TrigObj::Trigger { actions, .. }) => Some(std::mem::take(actions)),
            _ => None,
        }
    }

    fn register(&mut self, obj: TrigObj) -> i32 {
        let h = self.next_handle;
        self.next_handle += 1;
        self.objects.insert(h, obj);
        h
    }

    /// 桥侧叶登记（`Filter(code)` 原生——Z5：与 Condition 同建 CFilterFunc）。
    pub(crate) fn attach_boolexpr(&mut self, handle: i32, expr: BoolExpr) {
        self.objects.insert(handle, TrigObj::BoolExpr(expr));
    }

    fn trigger_of(&self, handle: i32) -> Option<&TrigObj> {
        match self.objects.get(&handle) {
            Some(t @ TrigObj::Trigger { .. }) => Some(t),
            _ => None,
        }
    }

    fn trigger_of_mut(&mut self, handle: i32) -> Option<&mut TrigObj> {
        match self.objects.get_mut(&handle) {
            Some(t @ TrigObj::Trigger { .. }) => Some(t),
            _ => None,
        }
    }

    fn null_slot() -> Slot {
        Slot { kind: 0, value: 0 }
    }

    fn bool_slot(v: bool) -> Slot {
        Slot {
            kind: crate::jass::slot_kind::BOOLEAN,
            value: i32::from(v),
        }
    }

    fn handle_slot(h: i32) -> Slot {
        Slot {
            kind: crate::jass::slot_kind::HANDLE,
            value: h,
        }
    }

    /// native 调用分派。
    ///
    /// `Ok(Some(slot))`＝本域 native 已执行；`Ok(None)`＝非本域名（调用方
    /// 回落其余桥面）；`Err`＝本域名但证据未闭合（结构化拒绝）。
    pub fn call(&mut self, name: &str, args: &[Slot]) -> Result<Option<Slot>, TriggerUnsupported> {
        match name {
            // FUN_6f1deda0：生成器槽 0 建对象+挂接链（kind 取域对象表项 0／1）
            // +句柄注册。
            "CreateTrigger" => Ok(Some(Self::handle_slot(self.register(TrigObj::Trigger {
                conditions: Vec::new(),
                actions: Vec::new(),
                flag_020: 0,
                // 挂接链初值＝类型级 kind 源的 fire 门分量（C8）。建模锚＝E-0269
                // §4 消费桥推断（analyst-inference）：新触发器运行期 fire 门
                // kind≠0、折算 kind∈{2,6}（AND 折算）——**不得**按 kind=0→OR
                // 空=false 建模（U-B1 现产品缺陷根因）。
                gate_kind_064: self.kinds.gate_initial as u8,
                eval_count_058: 0,
                exec_count_05c: 0,
                pending_060: 0,
                last_result_074: 0,
                destroy_requested: false,
            })))),
            // FUN_6f1db5c0：code→CFilterFunc 叶。
            "Condition" => {
                let entry = args.first().map(|s| s.value as u32).unwrap_or(0);
                Ok(Some(Self::handle_slot(
                    self.register(TrigObj::BoolExpr(BoolExpr::Leaf(entry))),
                )))
            }
            // FUN_6f1da700/6f1f17a0：双操作数 boolexpr 节点——setter FUN_6f1e7590
            // 的 is-a 'bExp' 门（非 bExp 族实参按空；C1／E8）。
            "And" | "Or" => {
                let (a, b) = (
                    args.first().map(|s| s.value).unwrap_or(0),
                    args.get(1).map(|s| s.value).unwrap_or(0),
                );
                let (a, b) = boolexpr::setter_args(self, a, b);
                let node = if name == "And" {
                    BoolExpr::And(a, b)
                } else {
                    BoolExpr::Or(a, b)
                };
                Ok(Some(Self::handle_slot(
                    self.register(TrigObj::BoolExpr(node)),
                )))
            }
            // FUN_6f1f1600：单操作数（内联写对象 +0x24——子式同门）。
            "Not" => {
                let a = args.first().map(|s| s.value).unwrap_or(0);
                let a = if self.boolexpr_node(a).is_some() {
                    a
                } else {
                    NIL
                };
                Ok(Some(Self::handle_slot(
                    self.register(TrigObj::BoolExpr(BoolExpr::Not(a))),
                )))
            }
            // FUN_6f1f9050→FUN_6f278820：恒建 tcnd 包装并头插入表（null 亦然）；
            // [包装+0x24]＝c 当且仅当 c is-a 'bExp'。
            "TriggerAddCondition" => {
                let t = args.first().map(|s| s.value).unwrap_or(0);
                let expr = args.get(1).map(|s| s.value).unwrap_or(0);
                let inner = boolexpr::setter_args(self, expr, NIL).0;
                if let Some(TrigObj::Trigger { conditions, .. }) = self.trigger_of_mut(t) {
                    conditions.push(inner);
                    let wrapper = self.register(TrigObj::Wrapper(inner));
                    Ok(Some(Self::handle_slot(wrapper)))
                } else {
                    Ok(Some(Self::null_slot()))
                }
            }
            // FUN_6f1f9010：code→CTriggerAction 包+注册。
            "TriggerAddAction" => {
                let t = args.first().map(|s| s.value).unwrap_or(0);
                let entry = args.get(1).map(|s| s.value as u32).unwrap_or(0);
                if let Some(TrigObj::Trigger { actions, .. }) = self.trigger_of_mut(t) {
                    actions.push(entry);
                    let wrapper = self.register(TrigObj::Wrapper(t));
                    Ok(Some(Self::handle_slot(wrapper)))
                } else {
                    Ok(Some(Self::null_slot()))
                }
            }
            // FUN_6f1f9100→FUN_6f279d30(0)：压槽 2→[0x58]++→[0x5c]++→动作环
            // FUN_6f279d80(0)——动作按添加序同步执行（产品=推入 pending，由 VM
            // 0x15 收尾排空——时序等价：动作 native 先于 0x15 后续指令）。
            // **不调折算环／聚合器**（Z7／E9）。TriggerExecuteWait
            // （0x6f1f9120）与 TriggerExecute 同体、仅 wait 位参不同：
            // FUN_6f279d30(1)→FUN_6f279d80(param)→FUN_6f27a5e0 首段把位参
            // 落 [会话+0x6c]（6f27a5e0 体直证；**消费方 FUN_6f27a190 未逐**
            // ——本产品无会话对象，wait 位不建模；动作环执行面同体）。
            "TriggerExecute" | "TriggerExecuteWait" => {
                let t = args.first().map(|s| s.value).unwrap_or(0);
                if self.trigger_of(t).is_some() {
                    let mut realm = self.realm(t);
                    boolexpr::execute(&mut realm);
                    let actions = match realm.host.trigger_of(t) {
                        Some(TrigObj::Trigger { actions, .. }) => actions.clone(),
                        _ => Vec::new(),
                    };
                    realm.host.pending.extend(
                        actions
                            .iter()
                            .map(|&entry| PendingAction { entry, trigger: t }),
                    );
                }
                Ok(Some(Self::null_slot()))
            }
            // FUN_6f1f90e0→FUN_6f2798b0：null→EAX=0；压槽 2→聚合器（折算环
            // FUN_6f278bb0+七路表 FUN_6f279170 真执行）→弹槽 2；**不增 [0x58]**
            // （Z7／E9）。带叶条件＝宿主层无 VM 可调→结构化停（U1）；空码叶＝
            // 计 0 非停（U2 定谳＋C9，2026-12-06）。
            "TriggerEvaluate" => {
                let t = args.first().map(|s| s.value).unwrap_or(0);
                if self.trigger_of(t).is_none() {
                    return Ok(Some(Self::bool_slot(false)));
                }
                let mut realm = self.realm(t);
                match boolexpr::evaluate(&mut realm) {
                    Ok(eax) => Ok(Some(Self::bool_slot(eax != 0))),
                    Err(e) => Err(TriggerUnsupported {
                        what: e.what,
                        anchor: e.anchor,
                    }),
                }
            }
            // FUN_6f1f90a0→FUN_6f278dc0：解析门（FUN_6f1d1410）null/类型不符
            // →静默 void；命中→清 [trig+0x44] 动作链（条件/事件/计数不动）。
            // E-0245 增补 JGAP-EV Q2 消费（2026-12-07）。
            "TriggerClearActions" => {
                let t = args.first().map(|s| s.value).unwrap_or(0);
                self.clear_trigger_actions(t);
                Ok(Some(Self::null_slot()))
            }
            // FUN_6f1df7d0（E-0245 增补 JGAP-EV Q2 壳体 12 条＋E-0292 定谳）：
            // 解析门（FUN_6f1d1410）null/类型不符→静默 void（pop ebp; ret，
            // EAX=0——emu E3）；命中→尾跳 [vt+0x5c]（槽23 共享体 0x6f0385d0，
            // CTriggerWar3/CGroup 继承直读）→PrRelation 真体 0x6f10a830：
            // [桶+0x20]==0 幂等门→CSiRequest<VPrRelation> 登记（emu E4）。
            // **引擎无立即表清/句柄除名/排程取消**（清表原语三联分立；真回收=
            // 请求泵，E-0292 未决① 沿留）——产品=destroy_requested 一次性旗标
            // （幂等静默），与 DestroyTimer/DestroyGroup 同形。
            "DestroyTrigger" => {
                if let Some(TrigObj::Trigger {
                    destroy_requested, ..
                }) = self.trigger_of_mut(args.first().map(|s| s.value).unwrap_or(0))
                {
                    *destroy_requested = true;
                }
                Ok(Some(Self::null_slot()))
            }
            _ => Ok(None),
        }
    }

    /// 取走 TriggerExecute 推入的动作进入字（VM 重入排空协议的宿主侧——
    /// **全量**取走嵌套环；fire 环余留=[`Self::pop_pending_action_entry`]
    /// 队列，互不越界）。
    pub fn take_pending_action_entries(&mut self) -> Vec<u32> {
        self.take_pending_actions()
            .into_iter()
            .map(|p| p.entry)
            .collect()
    }

    /// 同上，条目携所属触发器（槽 2 窗口目标——产品桥 `native.rs` 重入排空用）。
    pub fn take_pending_actions(&mut self) -> Vec<PendingAction> {
        std::mem::take(&mut self.pending)
    }

    /// Take only the actions appended by the current dispatch.
    pub(crate) fn take_nested_action_tail(&mut self, count: usize) -> Vec<PendingAction> {
        self.pending.split_off(self.pending.len() - count)
    }

    /// 弹出单条待执行动作进入字（分发站点火→泵逐条执行面=fire 环；
    /// 嵌套 TriggerExecute 在 VM 0x15 尾由重入协议即时排空=引擎嵌套动作
    /// 环形——两环分立，见 `ring` 字段注记）。
    pub fn pop_pending_action_entry(&mut self) -> Option<u32> {
        if self.ring.is_empty() {
            None
        } else {
            Some(self.ring.remove(0))
        }
    }

    /// 条件评估（TriggerEvaluate 体 FUN_6f2798b0 的聚合器面——折算环
    /// FUN_6f278bb0〔遍历＝入表序、AND/OR 并行折跨条件无短路〕+七路表
    /// FUN_6f279170〔first=[+0x58]==1、全路径写回 [+0x74]〕，转录在
    /// [`crate::world_runtime::boolexpr`]）。句柄不解析＝无聚合面（返 false）。
    /// 带叶条件＝宿主层结构化停（U1）；空码叶＝计 0（C9）。
    pub fn aggregate(&mut self, handle: i32) -> Result<bool, EvalUnsupported> {
        if self.trigger_of(handle).is_none() {
            return Ok(false);
        }
        let mut realm = self.realm(handle);
        boolexpr::evaluate(&mut realm).map(|eax| eax != 0)
    }

    /// 对账面：句柄→对象查询。
    pub fn object(&self, handle: i32) -> Option<&TrigObj> {
        self.objects.get(&handle)
    }

    /// 对账面：boolexpr 树解析（仅 `bExp` 族——tcnd 包装不再入树〔勘误候选 15〕）。
    pub fn boolexpr(&self, handle: i32) -> Option<&BoolExpr> {
        match self.objects.get(&handle) {
            Some(TrigObj::BoolExpr(b)) => Some(b),
            _ => None,
        }
    }

    /// 对账面：句柄→boolexpr 对象节点（C1；空句柄／非 `bExp` 族〔含 tcnd 包装、
    /// 触发器句柄〕／不可达＝None——即「空子式」）。
    pub fn boolexpr_node(&self, handle: i32) -> Option<ExprNode> {
        ExprRealm::boolexpr_node(self, handle)
    }

    /// 对账面：句柄是否 `bExp` 族对象（建式 is-a 门）。
    pub fn is_boolexpr(&self, handle: i32) -> bool {
        self.boolexpr_node(handle).is_some()
    }

    /// 分发站访问面（E-0211 增补P M②/M⑤ 消费，刀6）：触发器对象可变引用
    /// （非 Trigger 对象/句柄空=None；分发站=`crate::script_runtime::trigger_events`）。
    pub fn trigger_mut(&mut self, handle: i32) -> Option<&mut TrigObj> {
        self.trigger_of_mut(handle)
    }

    /// 分发站点火尾（FUN_6f27c020→FUN_6f279d80(0) 动作环——与 TriggerExecute
    /// 同一动作环体，param_1=0）：把目标触发器动作按添加序推入 **fire 环**
    /// （`ring`——与 TriggerExecute 嵌套环分立，见字段注记）。
    /// 返回推入数（句柄空/非触发器=0）。
    /// 嵌套动作环入队（同步 fire 面——E-0266 RemovePlayer 消费：引擎
    /// fire wrapper→动作环 FUN_6f27a5e0 同步执行=TriggerExecute 嵌套协议
    /// 同形；产品=推入 `pending` 由 VM 0x15 收尾排空）。
    pub fn enqueue_nested_actions(&mut self, handle: i32) -> usize {
        let actions = match self.trigger_of(handle) {
            Some(TrigObj::Trigger { actions, .. }) => actions.clone(),
            _ => Vec::new(),
        };
        let n = actions.len();
        self.pending
            .extend(actions.iter().map(|&entry| PendingAction {
                entry,
                trigger: handle,
            }));
        n
    }

    pub fn push_actions_for_fire(&mut self, handle: i32) -> usize {
        let actions = match self.trigger_of(handle) {
            Some(TrigObj::Trigger { actions, .. }) => actions.clone(),
            _ => Vec::new(),
        };
        let n = actions.len();
        self.ring.extend_from_slice(&actions);
        n
    }
}
