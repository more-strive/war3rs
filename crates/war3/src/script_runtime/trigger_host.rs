//! 触发器对象域宿主（E-0211 增补M 消费，2026-11-14；体级锚随项注记）。
//!
//! **证据面**（`evidence/summaries/e0211m-trigger.txt`+面2 既有 raw）：
//! - **CreateTrigger**＝FUN_6f1deda0：类型门（FUN_6f038b20）→会话+0x54
//!   生成器引用→**生成器虚调槽 7（vt+0x1c）**建 CTriggerWar3 对象→引用
//!   计数++→FUN_6f2651d0(handle,0) 句柄注册→返回句柄。句柄值=对象身份
//!   （GetHandleId 恒等——面2 定案）。
//! - **Condition(code)**＝FUN_6f1db5c0：FUN_6f266f90(code) 取函数对象→
//!   槽 7 建 CTriggerCondition 包装→注册。
//! - **And/Or/Not**＝FUN_6f1da700/6f1f17a0/6f1f1600：生成器建 boolexpr
//!   节点→操作数装载（Not 单操作数存对象 +0x24〔obj[9]〕；And 经
//!   FUN_6f1e7590 双操作数）→注册。
//! - **TriggerAddCondition**＝FUN_6f1f9050：FUN_6f1d1410 句柄→对象
//!   （类型 ID 门 0x2b61676c+0x20 旗标）→FUN_6f278820 挂接→注册
//!   triggercondition 句柄。
//! - **TriggerAddAction**＝FUN_6f1f9010：对象取→FUN_6f278690(code) 包
//!   CTriggerAction→注册 triggeraction 句柄。
//! - **TriggerExecute**＝FUN_6f1f9100→FUN_6f279d30：执行上下文推
//!   （FUN_6f26b980(2,·,0)）→+0x58/+0x5c 计数++→FUN_6f279d80→
//!   **动作环 FUN_6f27a5e0**：走 param_1+8 链表逐节点→TriggerActionNode
//!   分配（15 参槽编组 FUN_6f27a3f0）→**动作对象虚调槽 7=同步执行 JASS
//!   函数**；返回值不收集（动作为 takes nothing returns nothing）。
//!   **TriggerExecuteWait**（0x6f1f9120）同链仅 wait 位参 0→1——位参经
//!   FUN_6f279d80 透传落 [会话+0x6c]（6f27a5e0 首段体证）；消费方
//!   FUN_6f27a190 未逐=沿留，产品面与 TriggerExecute 同体。
//! - **TriggerEvaluate**（FUN_6f2798b0→聚合器）：增补P M① 已闭折算环
//!   FUN_6f278bb0+聚合器 FUN_6f279170 体级语义——本模块**真执行**
//!   [`TriggerHost::aggregate`]（AND/OR 并行折无短路+七槽表+acc 持久化）；
//!   boolexpr 子树求值（vt+0x78 各类型体）=P② 未闭：**条件在档=结构化停**
//!   （空条件表折算闭：AND=1/OR=0）；上下文推退（FUN_6f26b980(2,·,0)/
//!   FUN_6f26b710(2,1)）=栈域未建模注记。
//! - **明确不支持**：DestroyTrigger/TriggerClearActions（增补P M③ 已定性
//!   薄壳——槽23/槽13 共享销毁链体未转录）；事件注册族（TriggerRegisterXxx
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

/// 条件评估证据边界（结构化——锚=证据位）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EvalUnsupported {
    pub what: &'static str,
    pub anchor: u32,
}

/// 评估链锚（E-0211 增补P M①；与 trigger_events::va 同值——本模块内聚）。
pub mod va {
    /// 折算环 `FUN_6f278bb0`（192B；AND/OR 并行折无短路）。
    pub const FN_EVAL_LOOP: u32 = 0x6f27_8bb0;
    /// 聚合器 `FUN_6f279170`（160B；七槽跳表 @0x6f279210+0xa0）。
    pub const FN_EVAL_AGGREGATOR: u32 = 0x6f27_9170;
    /// 点火体 `FUN_6f27c020`（47B；计数→kind 门→评估→TEST→动作环）。
    pub const FN_FIRE: u32 = 0x6f27_c020;
}

/// 句柄起点（0..0x1000 保留给槽号域——产品面区分面，引擎无此约束）。
const HANDLE_BASE: i32 = 0x1000;

/// 触发器域 native 未闭合面（结构化拒绝——锚=证据位）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TriggerUnsupported {
    pub what: &'static str,
    pub anchor: u32,
}

/// boolexpr 树节点（And/Or/Not/叶子=Condition(code)——操作数域按发射体）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoolExpr {
    /// Condition(code)：叶=JASS 条件函数进入字。
    Leaf(u32),
    And(i32, i32),
    Or(i32, i32),
    Not(i32),
}

/// 域对象。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrigObj {
    Trigger {
        /// 已挂 boolexpr 句柄（添加序）。
        conditions: Vec<i32>,
        /// 已挂动作进入字（添加序——动作环执行序；**插入位未证**：挂接体
        /// FUN_6f278690 未取，走序（节点+4=next）闭——产品=添加序承载）。
        actions: Vec<u32>,
        /// `[trig+0x20]` 使能旗标（==0 各门放行；E-0211 增补P M⑤ 字段表；
        /// 写方未在档——默认 0=启用）。
        flag_020: i32,
        /// `[trig+0x64]` CAgentPtr 单元 B 指向 boolexpr 的算子码（fire 体
        /// kind≠0 门读数——FUN_6f039860 经单元解析被指对象 +0x78）。
        /// **写方未定位=P④、值↔ctor 映射未证=P③**：显式输入，默认 0=
        /// 引擎 kind==0「不评估不执行」门（FUN_6f27c020 TEST 定谳）。
        gate_kind_064: u8,
        /// `[trig+0x48]` CAgentPtr 单元 A 同上读数（折算环+聚合器的 kind 源
        /// ——FUN_6f278bb0/6f279170 均经 +0x48 单元）。P③/P④ 边界同上。
        eval_kind_048: u8,
        /// `[trig+0x58]` 求值计数（fire 体 ++；==1 兼作首条件旗）。
        eval_count_058: u32,
        /// `[trig+0x5c]` 执行计数（评估过 TEST 后 ++）。
        exec_count_05c: u32,
        /// `[trig+0x60]` 待决/等待计数（特例键 0x80274 递减 clamp≥0）。
        pending_060: i32,
        /// `[trig+0x74]` 末次求值结果累加器（聚合器全支写——M①）。
        last_result_074: i32,
    },
    BoolExpr(BoolExpr),
    /// triggercondition/triggeraction 包装句柄（AddCondition/AddAction 的
    /// 返回值——引擎各自注册新句柄；产品=包装既有对象）。
    Wrapper(i32),
}

/// 触发器对象域宿主（产品面纯模型——句柄注册表+boolexpr 树+动作队列）。
#[derive(Debug, Default)]
pub struct TriggerHost {
    objects: BTreeMap<i32, TrigObj>,
    next_handle: i32,
    /// TriggerExecute 推入的动作进入字（添加序；由桥的
    /// `take_reentrant_calls` 全量取走=嵌套动作环）。
    pending: Vec<u32>,
    /// fire 通路动作环（分发站点火 [`Self::push_actions_for_fire`] 压入、
    /// [`Self::pop_pending_action_entry`] 逐条弹出）。**与 `pending` 分队**
    /// （刀16 勘正）：引擎=每触发器独立动作链表，各动作环调用
    /// （FUN_6f27a5e0）走自己的链——fire 环与 TriggerExecute 嵌套环分立；
    /// 单队列会让嵌套环的 0x15 尾排空**误吞外层 fire 环的余留动作**。
    ring: Vec<u32>,
    /// 战斗事件通知池（P2 战斗基础刀面——Pending 承载，见 [`BattleEventNotice`]）。
    battle_notices: Vec<BattleEventNotice>,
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

impl TriggerHost {
    pub fn new() -> Self {
        TriggerHost {
            objects: BTreeMap::new(),
            next_handle: HANDLE_BASE,
            pending: Vec::new(),
            ring: Vec::new(),
            battle_notices: Vec::new(),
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

    fn register(&mut self, obj: TrigObj) -> i32 {
        let h = self.next_handle;
        self.next_handle += 1;
        self.objects.insert(h, obj);
        h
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

    /// boolexpr 句柄解析（含 Wrapper 解引一层——AddCondition 返回值可再入树）。
    fn boolexpr_of(&self, handle: i32) -> Option<&BoolExpr> {
        match self.objects.get(&handle) {
            Some(TrigObj::BoolExpr(b)) => Some(b),
            Some(TrigObj::Wrapper(inner)) => match self.objects.get(inner) {
                Some(TrigObj::BoolExpr(b)) => Some(b),
                _ => None,
            },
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
            // FUN_6f1deda0：生成器槽 7 建对象+句柄注册。
            "CreateTrigger" => Ok(Some(Self::handle_slot(self.register(TrigObj::Trigger {
                conditions: Vec::new(),
                actions: Vec::new(),
                flag_020: 0,
                // E-0269 §4 消费桥推断（analyst-inference 双锚：引擎 melee
                // 实测武装〔语料接线〕+折算环 asm 零条件 AND∈{2,6}=true）：
                // 新触发器运行期根 kind∈{2,6}（AND 折算）——**不得**按
                // kind=0→OR 空=false 建模（U-B1 现产品缺陷根因）。ctor 嵌入
                // IntMini {0,−1,−1} 的 attach 实值=运行期 dump 沿留（e0269
                // 未决①），产品按 AND 族初值承载。
                gate_kind_064: 2,
                eval_kind_048: 2,
                eval_count_058: 0,
                exec_count_05c: 0,
                pending_060: 0,
                last_result_074: 0,
            })))),
            // FUN_6f1db5c0：code→CTriggerCondition 包装。
            "Condition" => {
                let entry = args.first().map(|s| s.value as u32).unwrap_or(0);
                Ok(Some(Self::handle_slot(
                    self.register(TrigObj::BoolExpr(BoolExpr::Leaf(entry))),
                )))
            }
            // FUN_6f1da700/6f1f17a0：双操作数 boolexpr 节点。
            "And" | "Or" => {
                let (a, b) = (
                    args.first().map(|s| s.value).unwrap_or(0),
                    args.get(1).map(|s| s.value).unwrap_or(0),
                );
                let node = if name == "And" {
                    BoolExpr::And(a, b)
                } else {
                    BoolExpr::Or(a, b)
                };
                Ok(Some(Self::handle_slot(
                    self.register(TrigObj::BoolExpr(node)),
                )))
            }
            // FUN_6f1f1600：单操作数（存对象 +0x24）。
            "Not" => {
                let a = args.first().map(|s| s.value).unwrap_or(0);
                Ok(Some(Self::handle_slot(
                    self.register(TrigObj::BoolExpr(BoolExpr::Not(a))),
                )))
            }
            // FUN_6f1f9050：挂 boolexpr→注册 triggercondition 句柄。
            "TriggerAddCondition" => {
                let t = args.first().map(|s| s.value).unwrap_or(0);
                let expr = args.get(1).map(|s| s.value).unwrap_or(0);
                if let Some(TrigObj::Trigger { conditions, .. }) = self.trigger_of_mut(t) {
                    conditions.push(expr);
                    let wrapper = self.register(TrigObj::Wrapper(expr));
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
            // FUN_6f1f9100→FUN_6f279d30→动作环 FUN_6f27a5e0：动作按添加序
            // 同步执行（产品=推入 pending，由 VM 0x15 收尾排空——时序等价：
            // 动作 native 先于 0x15 后续指令）。TriggerExecuteWait
            // （0x6f1f9120）与 TriggerExecute 同体、仅 wait 位参不同：
            // FUN_6f279d30(1)→FUN_6f279d80(param)→FUN_6f27a5e0 首段把位参
            // 落 [会话+0x6c]（6f27a5e0 体直证；**消费方 FUN_6f27a190 未逐**
            // ——本产品无会话对象，wait 位不建模；动作环执行面同体）。
            "TriggerExecute" | "TriggerExecuteWait" => {
                let t = args.first().map(|s| s.value).unwrap_or(0);
                let actions = match self.trigger_of(t) {
                    Some(TrigObj::Trigger { actions, .. }) => actions.clone(),
                    _ => Vec::new(),
                };
                self.pending.extend_from_slice(&actions);
                Ok(Some(Self::null_slot()))
            }
            // FUN_6f2798b0→聚合器 FUN_6f279170（增补P M① 体级闭合）：
            // 真折算+七槽表；句柄解析门失败=返 false（FUN_6f1d1410 失败路）。
            // 条件在档=P② 结构化停；本 native 无点火头 ++（面2 序）。
            "TriggerEvaluate" => {
                let t = args.first().map(|s| s.value).unwrap_or(0);
                let count = match self.trigger_of(t) {
                    Some(TrigObj::Trigger { eval_count_058, .. }) => *eval_count_058,
                    _ => return Ok(Some(Self::bool_slot(false))),
                };
                match self.aggregate(t, count) {
                    Ok(v) => Ok(Some(Self::bool_slot(v))),
                    Err(e) => Err(TriggerUnsupported {
                        what: e.what,
                        anchor: e.anchor,
                    }),
                }
            }
            // FUN_6f1df7d0/FUN_6f1f90a0 体未取（引用计数释放/清链语义）。
            "DestroyTrigger" => Err(TriggerUnsupported {
                what: "DestroyTrigger（FUN_6f1df7d0 体未取）",
                anchor: 0x6f1d_f7d0,
            }),
            "TriggerClearActions" => Err(TriggerUnsupported {
                what: "TriggerClearActions（FUN_6f1f90a0 体未取）",
                anchor: 0x6f1f_90a0,
            }),
            _ => Ok(None),
        }
    }

    /// 取走 TriggerExecute 推入的动作进入字（VM 重入排空协议的宿主侧——
    /// **全量**取走嵌套环；fire 环余留=[`Self::pop_pending_action_entry`]
    /// 队列，互不越界）。
    pub fn take_pending_action_entries(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.pending)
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

    /// 条件评估（E-0211 增补P M① 体级转录——FUN_6f278bb0+FUN_6f279170）。
    ///
    /// **折算环**：走条件链（链锚 +0x34/+0x38、节点 +4=next——遍历向与插入
    /// 反序，折算可交换故语义无差），逐条件 `v = obj ? obj.vt+0x78() : 0`；
    /// AND 折累（初 1，&=v≠0）与 OR 折累（初 0，|=v≠0）**并行无短路**；
    /// kind∈{2,6} 返 AND 折否则 OR 折（尾 CMOVNZ）。**空条件表**：AND=1/
    /// OR=0（初值直落——闭语义）。
    ///
    /// **聚合器**（FUN_6f279170）：first=[+0x58]==1（`first_flag_count`=
    /// 计数当前值——点火体 ++ 后传入/TriggerEvaluate 原值传入）；acc=
    /// [+0x74] 旧值；kind=+0x48 单元算子码（`TrigObj::Trigger` 的
    /// `eval_kind_048` 字段）；七槽表 case0·2=直返折算/1=取反/3=!first∧
    /// acc≠result/4·6=result∧(first∨acc==0)/5=!result∧(first∨acc≠0)/
    /// 默认=0；**全支写** [+0x74]=result。
    ///
    /// **P② 边界**：boolexpr 各类型 vt+0x78 求值体未取——条件在档=结构化
    /// 停（不猜值）；kind↔ctor 写值映射经 E-0269 §4 消费桥收口（新触发器
    /// =AND 族 2/2 初值——引擎行为一致面建模）。
    pub fn aggregate(
        &mut self,
        handle: i32,
        first_flag_count: u32,
    ) -> Result<bool, EvalUnsupported> {
        let Some(TrigObj::Trigger {
            conditions,
            eval_kind_048,
            last_result_074,
            ..
        }) = self.objects.get_mut(&handle)
        else {
            // 句柄不解析=无聚合面（调用方按门形处理；TriggerEvaluate 返 false）。
            return Ok(false);
        };
        let kind = *eval_kind_048;
        // 折算环 FUN_6f278bb0：AND/OR 并行折无短路——**初值即空表结果**
        // （AND 折累初 1/OR 折累初 0，闭语义）；条件在档=首条件即结构化停
        // （引擎恒走完全表，产品不猜单条件值——累计形随 P② 闭合恢复）。
        let (and_acc, or_acc) = (true, false);
        for &cond in conditions.iter() {
            // P②：该条件的 boolexpr vt+0x78 求值体未取。树在档性不改变边界。
            let _ = self.boolexpr_of(cond);
            return Err(EvalUnsupported {
                what: "boolexpr vt+0x78 子树求值体未取（P②——条件在档触发器评估）",
                anchor: va::FN_EVAL_LOOP,
            });
        }
        let fold = if kind == 2 || kind == 6 {
            and_acc
        } else {
            or_acc
        };
        // 聚合器 FUN_6f279170 七槽表（acc=旧值读先于写）。
        let first = first_flag_count == 1;
        let acc = *last_result_074;
        let out = match kind {
            0 | 2 => fold,
            1 => !fold,
            3 => !first && acc != fold as i32,
            4 | 6 => fold && (first || acc == 0),
            5 => !fold && (first || acc != 0),
            _ => false,
        };
        *last_result_074 = fold as i32;
        Ok(out)
    }

    /// 对账面：句柄→对象查询。
    pub fn object(&self, handle: i32) -> Option<&TrigObj> {
        self.objects.get(&handle)
    }

    /// 对账面：boolexpr 树解析（Wrapper 解引）。
    pub fn boolexpr(&self, handle: i32) -> Option<&BoolExpr> {
        self.boolexpr_of(handle)
    }

    /// 分发站访问面（E-0211 增补P M②/M⑤ 消费，刀6）：触发器对象可变引用
    /// （非 Trigger 对象/句柄空=None；分发站=`crate::script_runtime::trigger_events`）。
    pub fn trigger_mut(&mut self, handle: i32) -> Option<&mut TrigObj> {
        self.trigger_of_mut(handle)
    }

    /// 双 kind 单元写面（+0x64 门 kind 与 +0x48 折算/聚合 kind）。**P③/P④
    /// 已由 E-0269 §4 收口**（消费桥推断：新触发器=AND 族〔ctor 初值 2/2，
    /// 见 `Trigger` 构造〕；写方运行期 dump=e0269 未决①沿留）——本面保留
    /// 为非 AND 族测试与运行期写方落码后的供给通道。非触发器=No-op。
    pub fn set_eval_kinds(&mut self, handle: i32, gate_kind_064: u8, eval_kind_048: u8) {
        if let Some(TrigObj::Trigger {
            gate_kind_064: g,
            eval_kind_048: e,
            ..
        }) = self.trigger_of_mut(handle)
        {
            *g = gate_kind_064;
            *e = eval_kind_048;
        }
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
        self.pending.extend_from_slice(&actions);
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
