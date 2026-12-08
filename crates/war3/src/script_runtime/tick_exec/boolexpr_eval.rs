//! 域层（VM 外）触发器 realm——E-0211 增补Z 消费（2026-12-05）：条件叶同步调码
//! （C2）。fire 路径（GameTick 族1／各 emit 面）无 VM 在场，叶＝以会话域压边界
//! 帧跑单个进入字（`runtime::run_core_entry`——与动作环同一函数＝在库机制，非新
//! 协议）；native 臂内（VM 在场）仍走宿主层结构化停（未接项 U1）。
//!
//! 槽 2 窗口：分发站上下文栈四压 {2,trig,0}/{4,源,1}/{5,源句柄,1}/{6,键−0x80200}
//! →点火体（条件求值＋动作环）→四退——产品以 [`TickExecDomain::fire_trigger`]
//! 的调用窗承载槽 2（`GetTriggeringTrigger` 读回）；槽 4/5/6 由各调用点承载。

use std::collections::BTreeMap;

use crate::script_runtime::boot::CompiledProgram;
use crate::script_runtime::stream_vm::{StringHeap, VarCell, VmError, VmExit};
use crate::script_runtime::trigger_events::{self, DispatchOutcome, EvalInput};
use crate::script_runtime::trigger_host::{HostAccess, TriggerHost};
use crate::world_runtime::boolexpr::{
    CondRemoval, EvalBlocked, ExprNode, ExprRealm, LeafOutcome, TriggerRealm,
};

use super::runtime::run_core_entry;
use super::{TickExecCore, TickExecDomain, TriggerJournalOp};

/// 动作环逐条执行记录（进入字→退出）。
type ActionRuns = Vec<(u32, Result<VmExit, VmError>)>;

/// 域层触发器 realm：`core`＝桥（宿主对象域＋ctx 槽）、`globals`/`strings`＝跨泵
/// 持久的 VM 会话域、`program`＝当前脚本单元。
pub(crate) struct CoreRealm<'a> {
    pub(crate) core: &'a mut TickExecCore,
    pub(crate) globals: &'a mut BTreeMap<String, VarCell>,
    pub(crate) strings: &'a mut StringHeap,
    pub(crate) program: &'a CompiledProgram<'a>,
    pub(crate) trigger: i32,
}

impl HostAccess for CoreRealm<'_> {
    fn host(&mut self) -> &mut TriggerHost {
        &mut self.core.host
    }

    fn trigger(&self) -> i32 {
        self.trigger
    }
}

impl ExprRealm for CoreRealm<'_> {
    fn boolexpr_node(&self, handle: i32) -> Option<ExprNode> {
        self.core.host.boolexpr_node(handle)
    }

    /// 叶求值（Z5 门序的域内等价）：①`code==0`＝空码叶——引擎调码体见内层码空
    /// 直返 1 不写出参（Z-2§1 F2），无 VM 调用，偏差①计 0（C9，2026-12-06——旧注
    /// 「U2 不选边＝结构化停」作废）；②进入字非本程序函数＝句柄不解析→**真**且
    /// 不调 VM；③调码＝同步跑该进入字，`EAX=(状态码==1)?出参原值:0`（C2）。
    /// **C13 调码壳全形（Z-3§1，2026-12-07）**：③面即引擎调码壳
    /// `FUN_6f1bfac0` 的产品承载——出参清零（引擎 0x6f1bfb28 先清
    /// `[out]=0`；产品 `VmExit.return_value=None`→`unwrap_or(0)` 同形，
    /// **op 预算耗尽 rc=2 出参零写＝超时叶 0 确定面**，emu H1.oplimit）；
    /// 状态臂 1/2/6 三特判＝引擎体内销临时子 VM 置空（产品＝逐调新建实例、
    /// drop 即销＝结构面差异登记——缓存槽状态 0/3/4/7「留槽调用方 eval 尾
    /// 销」面无产品对位）；状态 2 附引擎日志臂 `FUN_6f18cb00("Script
    /// function timeout!", 码+1)`＝诊断通道、产品承载＝下方 `ConditionRun`
    /// 行 `status=2`（无引擎日志通道对位面——登记）；a5=+tex 上下文注入臂
    /// boolexpr 调码路恒 0（产品不建）。条件函数逐条落 journal
    /// （[`TriggerJournalOp::ConditionRun`]——失败不抹停点）。
    fn eval_leaf(&mut self, code: u32) -> Result<LeafOutcome, EvalBlocked> {
        if code == 0 {
            return Ok(LeafOutcome::InnerCodeEmpty);
        }
        if !self
            .program
            .loaded
            .funcs
            .iter()
            .any(|f| f.entry_word == code as usize)
        {
            return Ok(LeafOutcome::Unreachable);
        }
        let outcome = run_core_entry(self.core, self.globals, self.strings, self.program, code);
        self.core.journal_push(TriggerJournalOp::ConditionRun {
            trigger: self.trigger,
            entry: code,
            outcome: outcome.clone(),
        });
        Ok(match outcome {
            Ok(exit) => LeafOutcome::Ran {
                status: exit.code as i32,
                out: exit.return_value.unwrap_or(0),
            },
            // 产品面结构化失败（非引擎返回码——如条件函数内 native 结构化拒）：按
            // 「状态码≠1」计 0；停点已由上面的 ConditionRun 行承载，不在此抹除。
            Err(_) => LeafOutcome::Ran { status: 0, out: 0 },
        })
    }
}

impl TriggerRealm for CoreRealm<'_> {
    fn eval_count_058(&self) -> u32 {
        self.core.host.trigger_eval_count(self.trigger)
    }

    fn set_eval_count_058(&mut self, v: u32) {
        self.core.host.set_trigger_eval_count(self.trigger, v);
    }

    fn exec_count_05c(&self) -> u32 {
        self.core.host.trigger_exec_count(self.trigger)
    }

    fn set_exec_count_05c(&mut self, v: u32) {
        self.core.host.set_trigger_exec_count(self.trigger, v);
    }

    fn last_result_074(&self) -> i32 {
        self.core.host.trigger_last_result(self.trigger)
    }

    fn set_last_result_074(&mut self, v: i32) {
        self.core.host.set_trigger_last_result(self.trigger, v);
    }

    fn fold_kind(&self) -> i32 {
        self.core.host.kind_source().fold_kind
    }

    fn gate_kind_064(&self) -> i32 {
        self.core.host.trigger_gate_kind(self.trigger)
    }

    fn cond_inner(&self, index: usize) -> Option<i32> {
        self.core.host.trigger_cond_inner(self.trigger, index)
    }

    fn take_cond_removals(&mut self) -> Vec<CondRemoval> {
        self.core.host.take_trigger_cond_removals(self.trigger)
    }
}

impl TickExecDomain {
    /// 分发站＋点火（域层 realm：条件函数真求值）＋动作环（E-0211 增补Z C2／C6）。
    ///
    /// 槽 2 窗口：`push(vm,2,this,0)`→点火体〔条件求值＋动作环〕→`pop(vm,2,1)`
    /// ——`GetTriggeringTrigger` 在窗内读回目标触发器，窗外套回原值（分发站四压
    /// 四退的槽 2 分量）。返回分发站结果与动作环逐条执行记录（仅聚合真时非空）；
    /// 分发站逐门结果落 journal（`Dispatched`）。
    pub fn fire_trigger(
        &mut self,
        program: &CompiledProgram<'_>,
        trigger: i32,
        key: u32,
        source_valid: bool,
    ) -> (DispatchOutcome, ActionRuns) {
        let slot2 = &mut self
            .core
            .player_trig_geom
            .triggers
            .event_ctx
            .slot2_triggering_trigger;
        let saved_slot2 = *slot2;
        *slot2 = trigger;
        let outcome = {
            let mut realm = CoreRealm {
                core: &mut self.core,
                globals: &mut self.globals,
                strings: &mut self.strings,
                program,
                trigger,
            };
            trigger_events::dispatch_in(&mut realm, key, source_valid, EvalInput::Real)
        };
        // 分发站逐门结果落档（journal——刀16）。
        self.core.journal_push(TriggerJournalOp::Dispatched {
            trigger,
            key,
            outcome,
        });
        let mut runs = Vec::new();
        if let DispatchOutcome::Fired(report) = &outcome {
            if report.eval_passed {
                runs = self.drain_action_entries(program);
            }
        }
        self.core
            .player_trig_geom
            .triggers
            .event_ctx
            .slot2_triggering_trigger = saved_slot2;
        (outcome, runs)
    }
}
