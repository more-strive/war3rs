//! 分发站（FUN_6f27b0b0）＋点火体（FUN_6f27c020）可执行转录——E-0211 增补Z
//! 消费（2026-12-05）：泛化到触发器 realm，宿主层（[`dispatch`]——叶无 VM 可调）
//! 与域层（VM 外 fire、条件函数真求值——`tick_exec` 的 realm）共用同一门序。
//!
//! 门序（分发站逐门结果＝[`DispatchOutcome`]）：解析+型门（FUN_6f037350→
//! 'lga+'）→使能门（`[+0x20]==0` 放行）→特例键 0x80274（待决计数递减
//! clamp≥0，返 1 不点火）→源有效性门（读数供给——源对象内部域未建模）→点火体
//! [`boolexpr::fire`]：**[+0x58]++ 先行**→`kind([trig+0x64])==0` 即返→聚合器
//! （FUN_6f279170）→TEST 过→[+0x5c]++→动作环 FUN_6f279d80(0)。
//!
//! 上下文栈四压 {2,trig,0}/{4,源,1}/{5,源句柄,1}/{6,键−0x80200}（形状登记；
//! 槽 5 读回消费=GetExpiredTimer——tick_exec 承载；槽 2 窗口=域层 fire 承载）。

use crate::script_runtime::trigger_host::{HostAccess, TrigObj, TriggerHost};
use crate::world_runtime::boolexpr::{self, TriggerRealm};

use super::{DispatchOutcome, EvalInput, FireReport, KEY_PENDING_DECREMENT};

/// 分发站（宿主层——`TriggerHost` 直调；叶求值无 VM 在场：带叶条件＝结构化停
/// 〔未接项 U1〕；无叶树精确求值）。
///
/// `source_valid`=源有效性门读数（源对象内部域未建模——读数供给）。
/// **无自主触发面**——本函数只被显式调用（源侧 walker=E-0231 增补Q 定谳
/// FUN_6f0370f0；消费接线=`crate::script_runtime::tick_exec`）。
pub fn dispatch(
    host: &mut TriggerHost,
    target_trigger: i32,
    event_key: u32,
    source_valid: bool,
    eval: EvalInput,
) -> DispatchOutcome {
    dispatch_in(
        &mut host.realm(target_trigger),
        event_key,
        source_valid,
        eval,
    )
}

/// 分发站（realm 形——`R` 同时供给触发器 `this` 域 [`TriggerRealm`] 与宿主访问面
/// [`HostAccess`]）：域层以同步调码的 realm 调用即得条件函数真求值。
pub fn dispatch_in<R: TriggerRealm + HostAccess>(
    realm: &mut R,
    event_key: u32,
    source_valid: bool,
    eval: EvalInput,
) -> DispatchOutcome {
    let target_trigger = realm.trigger();
    // 解析+型门（FUN_6f037350→'lga+'）——读面一次绑定。
    let (flag_020, pending_060, eval_count, exec_count) =
        match realm.host().trigger_mut(target_trigger) {
            Some(TrigObj::Trigger {
                flag_020,
                pending_060,
                eval_count_058,
                exec_count_05c,
                ..
            }) => (*flag_020, *pending_060, *eval_count_058, *exec_count_05c),
            _ => return DispatchOutcome::TriggerNotResolved,
        };
    // 使能门（[+0x20]==0 放行）。
    if flag_020 != 0 {
        return DispatchOutcome::Disabled;
    }
    // 特例键 0x80274：待决计数递减 clamp≥0，返 1 不点火。
    if event_key == KEY_PENDING_DECREMENT {
        let remaining = (pending_060 - 1).max(0);
        if let Some(TrigObj::Trigger { pending_060, .. }) = realm.host().trigger_mut(target_trigger)
        {
            *pending_060 = remaining;
        }
        return DispatchOutcome::PendingDecrement { remaining };
    }
    // 源有效性门（读数供给）。
    if !source_valid {
        return DispatchOutcome::SourceInvalid;
    }
    // 上下文栈四压 {2,trig,0}/{4,源,1}/{5,源句柄,1}/{6,键−0x80200}（形状
    // 登记；栈域未建模；槽 5 读回消费=GetExpiredTimer——tick_exec 承载）。
    let (kind_gate_open, evaluated, eval_passed, new_eval_count, exec_after) = match eval {
        EvalInput::Reading { gate_kind, result } => {
            let kind_gate_open = gate_kind != 0;
            // 点火头 ++ 先行（引擎序：++→kind 门→评估）。
            let new_eval_count = eval_count + 1;
            if let Some(TrigObj::Trigger { eval_count_058, .. }) =
                realm.host().trigger_mut(target_trigger)
            {
                *eval_count_058 = new_eval_count;
            }
            if kind_gate_open {
                // 聚合器全支写 [trig+0x74]=result（评估执行即写）。
                if let Some(TrigObj::Trigger {
                    last_result_074, ..
                }) = realm.host().trigger_mut(target_trigger)
                {
                    *last_result_074 = i32::from(result);
                }
            }
            // 门关＝未评估、未过（点火体 kind==0 即返——不进聚合器）；读数通道
            // 同门：result 只在门开时成为评估结果。
            (
                kind_gate_open,
                kind_gate_open,
                kind_gate_open && result,
                new_eval_count,
                exec_count,
            )
        }
        EvalInput::Real => match boolexpr::fire(realm) {
            // 门关＝未评估、未过（点火体 kind==0 即返——不进聚合器）。
            Ok(fired) => (
                fired.gate_open,
                fired.gate_open,
                fired.gate_open && fired.run,
                realm.eval_count_058(),
                realm.exec_count_05c(),
            ),
            Err(e) => {
                return DispatchOutcome::EvalBlocked {
                    what: e.what,
                    anchor: e.anchor,
                }
            }
        },
    };
    let mut new_exec_count = exec_after;
    let mut actions_queued = 0;
    if evaluated && eval_passed {
        if matches!(eval, EvalInput::Reading { .. }) {
            new_exec_count += 1;
            if let Some(TrigObj::Trigger { exec_count_05c, .. }) =
                realm.host().trigger_mut(target_trigger)
            {
                *exec_count_05c = new_exec_count;
            }
        }
        // 动作环 FUN_6f279d80(0)——与 TriggerExecute 同环（fire 环推入）。
        actions_queued = realm.host().push_actions_for_fire(target_trigger);
    }
    DispatchOutcome::Fired(FireReport {
        eval_count_058: new_eval_count,
        kind_gate_open,
        evaluated,
        eval_passed,
        exec_count_05c: new_exec_count,
        actions_queued,
    })
}
