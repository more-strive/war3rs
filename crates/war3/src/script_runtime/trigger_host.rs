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
//! - **明确不支持**：TriggerEvaluate（FUN_6f2798b0→聚合器 FUN_6f279170
//!   已录但**单条件求值 FUN_6f278bb0/算子取 FUN_6f039860 体未取**——
//!   聚合序/短路语义未闭合；增补P M① 已闭其体级语义，但 kind↔ctor 映射
//!   P③ 未决+子树求值需 VM 执行=P②，本模块评估仍不实现——分发站点火
//!   路的评估=读数显式供给，见 trigger_events）；DestroyTrigger/TriggerClearActions
//!   （体未取；增补P M③ 已定性薄壳）；事件注册族（TriggerRegisterXxx——
//!   **增补P M② 已闭注册族+分发站链，消费=`crate::script_runtime::trigger_events`**；
//!   源侧 per-tick walker=E-0231 未决①同体，不实现）。
//!
//! 产品模型：句柄=i32 单调 id（自 0x1000 起——引擎句柄=对象指针位型，
//! 产品=不透明身份；GetHandleId 恒等语义下自洽）；动作存**进入字**
//! （u32——0x0f 函数引用槽值）；TriggerExecute 把动作进入字按添加序推入
//! `pending`，由 [`crate::script_runtime::stream_vm`] 的 0x15 重入排空
//! 协议（[`crate::script_runtime::stream_vm::NativeBridge::take_reentrant_calls`]）
//! 同步执行。

use std::collections::BTreeMap;

use crate::script_runtime::stream_vm::Slot;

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
        /// 已挂动作进入字（添加序——动作环执行序）。
        actions: Vec<u32>,
        /// `[trig+0x20]` 使能旗标（==0 各门放行；E-0211 增补P M⑤ 字段表；
        /// 写方未在档——默认 0=启用）。
        flag_020: i32,
        /// `[trig+0x58]` 求值计数（fire 体 ++；==1 兼作首条件旗）。
        eval_count_058: u32,
        /// `[trig+0x5c]` 执行计数（评估过 TEST 后 ++）。
        exec_count_05c: u32,
        /// `[trig+0x60]` 待决/等待计数（特例键 0x80274 递减 clamp≥0）。
        pending_060: i32,
        /// `[trig+0x74]` 末次求值结果累加器（聚合器全支写；产品侧评估
        /// 未建模=观测面，默认 0）。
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
    /// `take_reentrant_calls` 取走）。
    pending: Vec<u32>,
}

impl TriggerHost {
    pub fn new() -> Self {
        TriggerHost {
            objects: BTreeMap::new(),
            next_handle: HANDLE_BASE,
            pending: Vec::new(),
        }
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
            // 动作 native 先于 0x15 后续指令）。
            "TriggerExecute" => {
                let t = args.first().map(|s| s.value).unwrap_or(0);
                let actions = match self.trigger_of(t) {
                    Some(TrigObj::Trigger { actions, .. }) => actions.clone(),
                    _ => Vec::new(),
                };
                self.pending.extend_from_slice(&actions);
                Ok(Some(Self::null_slot()))
            }
            // FUN_6f2798b0→聚合器 FUN_6f279170 已录，但单条件求值
            // FUN_6f278bb0 与算子取 FUN_6f039860 体未取——聚合序/短路
            // 语义未闭合，结构化拒绝。
            "TriggerEvaluate" => Err(TriggerUnsupported {
                what: "TriggerEvaluate 条件聚合（FUN_6f278bb0/6f039860 体未取）",
                anchor: 0x6f27_8bb0,
            }),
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

    /// 取走 TriggerExecute 推入的动作进入字（VM 重入排空协议的宿主侧）。
    pub fn take_pending_action_entries(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.pending)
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

    /// 分发站点火尾（FUN_6f27c020→FUN_6f279d80(0) 动作环——与 TriggerExecute
    /// 同一动作环，param_1=0）：把目标触发器动作按添加序推入 pending。
    /// 返回推入数（句柄空/非触发器=0）。
    pub fn push_actions_for_fire(&mut self, handle: i32) -> usize {
        let actions = match self.trigger_of(handle) {
            Some(TrigObj::Trigger { actions, .. }) => actions.clone(),
            _ => Vec::new(),
        };
        let n = actions.len();
        self.pending.extend_from_slice(&actions);
        n
    }
}
