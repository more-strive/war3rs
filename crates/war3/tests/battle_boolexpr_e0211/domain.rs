//! 域层（VM 外）fire 的条件函数真求值 e2e（C2／C4／C6 消费）＋native 臂内
//! TriggerEvaluate／TriggerExecute 承载面（臂内带叶求值＝续体通道，见 `nested.rs`；
//! TriggerExecute 不评条件、动作经 0x15 重入排空执行）。
#![allow(dead_code)]

use war3::jass::EXIT_COMPLETED;
use war3::script_runtime::stream_vm::{VmError, VmExit};
use war3::script_runtime::tick_exec::TriggerJournalOp;
use war3::script_runtime::trigger_events::DispatchOutcome;
use war3::world_runtime::boolexpr::TriggerRealm;

use super::jass;

/// 四触发器同刻到期：gt 条件真；t2 两条件（先假后真——AND 折算且**全量求值**）；
/// t3 条件函数运行期非 1 状态码（除零）；t4 条件函数内 native 结构化拒。
/// （拒面发生器＝`GetTriggerUnit()`：零参——fire 事件源槽缺席〔CScriptEvent
/// ctx 生命周期＝fire 核窗口〕＝E-0263 §5 结构化拒，条件函数非事件窗恒拒。
/// 旧发生器 `GetTournamentScore(null)` 已落真臂〔E-0278 面③未决②定谳消费＝
/// JGAP-Q7-W〕不再拒；更旧发生器 `DestroyTrigger` 已落延迟请求登记静默形
/// 〔E-0245 Q2＋E-0292 消费 R137〕、`DestroyForce` 亦已同形翻面〔Force/Rect
/// 对齐刀〕。）
const SRC: &str = "\
type trigger extends handle
type player extends handle
globals
    trigger gt = null
    integer a_hits = 0
    integer c_hits = 0
    boolean saw = false
    integer a2 = 0
    integer c2a = 0
    integer c2b = 0
    integer zero = 0
    integer c4_hits = 0
    integer a4_hits = 0
endglobals
function c1 takes nothing returns boolean
    set c_hits = c_hits + 1
    set saw = (GetTriggeringTrigger() == gt)
    return true
endfunction
function a1 takes nothing returns nothing
    set a_hits = a_hits + 1
endfunction
function c2a_fn takes nothing returns boolean
    set c2a = c2a + 1
    return false
endfunction
function c2b_fn takes nothing returns boolean
    set c2b = c2b + 1
    return true
endfunction
function a2_fn takes nothing returns nothing
    set a2 = a2 + 1
endfunction
function c3 takes nothing returns boolean
    return 1 / zero
endfunction
function c4 takes nothing returns boolean
    set c4_hits = c4_hits + 1
    call GetTriggerUnit()
    return true
endfunction
function a4 takes nothing returns nothing
    set a4_hits = a4_hits + 1
endfunction
function arm takes nothing returns nothing
    local trigger t2 = null
    local trigger t3 = null
    local trigger t4 = null
    set gt = CreateTrigger()
    call TriggerAddAction(gt, function a1)
    call TriggerAddCondition(gt, Condition(function c1))
    call TriggerRegisterTimerEvent(gt, 0.05, false)
    set t2 = CreateTrigger()
    call TriggerAddAction(t2, function a2_fn)
    call TriggerAddCondition(t2, Condition(function c2a_fn))
    call TriggerAddCondition(t2, Condition(function c2b_fn))
    call TriggerRegisterTimerEvent(t2, 0.05, false)
    set t3 = CreateTrigger()
    call TriggerAddAction(t3, function a2_fn)
    call TriggerAddCondition(t3, Condition(function c3))
    call TriggerRegisterTimerEvent(t3, 0.05, false)
    set t4 = CreateTrigger()
    call TriggerAddAction(t4, function a4)
    call TriggerAddCondition(t4, Condition(function c4))
    call TriggerRegisterTimerEvent(t4, 0.05, false)
endfunction
function read_a_hits takes nothing returns integer
    return a_hits
endfunction
function read_c_hits takes nothing returns integer
    return c_hits
endfunction
function read_saw takes nothing returns integer
    if saw then
        return 1
    endif
    return 0
endfunction
function read_a2 takes nothing returns integer
    return a2
endfunction
function read_c2a takes nothing returns integer
    return c2a
endfunction
function read_c2b takes nothing returns integer
    return c2b
endfunction
function read_c4_hits takes nothing returns integer
    return c4_hits
endfunction
function read_a4_hits takes nothing returns integer
    return a4_hits
endfunction
";

#[test]
fn domain_fire_evaluates_conditions_for_real() {
    let out = jass::compile(SRC);
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "arm");
    // 未到期不点火。
    assert!(domain
        .on_game_tick(&program, true, false, 0.03)
        .fires
        .is_empty());
    let r = domain.on_game_tick(&program, true, false, 0.06);
    assert_eq!(r.fires.len(), 4, "四个定时触发器同刻到期（注册序）");
    let passed: Vec<bool> = r
        .fires
        .iter()
        .map(|f| match &f.dispatch {
            Some(DispatchOutcome::Fired(report)) => {
                assert!(report.kind_gate_open && report.evaluated);
                report.eval_passed
            }
            other => panic!("域层 fire 须真评估：{other:?}"),
        })
        .collect();
    assert_eq!(passed, vec![true, false, false, false]);
    // 动作环：仅条件真的触发器执行动作。
    let run_counts: Vec<usize> = r.fires.iter().map(|f| f.action_runs.len()).collect();
    assert_eq!(run_counts, vec![1, 0, 0, 0]);
    assert!(matches!(
        &r.fires[0].action_runs[0],
        (_, Ok(exit)) if exit.code == EXIT_COMPLETED
    ));

    // 条件函数执行逐条落 journal（ConditionRun）——失败不抹停点。
    let runs: Vec<(i32, Result<VmExit, VmError>)> = domain
        .core
        .trigger_journal()
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::ConditionRun {
                trigger, outcome, ..
            } => Some((*trigger, outcome.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(runs.len(), 5, "c1／c2a／c2b／c3／c4 各一次");
    let statuses: Vec<String> = runs
        .iter()
        .map(|(trigger, outcome)| match outcome {
            Ok(exit) => format!("{trigger}:{}", exit.code),
            Err(VmError::NativeUnsupported { name, .. }) => format!("{trigger}:拒:{name}"),
            Err(other) => format!("{trigger}:误:{other:?}"),
        })
        .collect();
    assert_eq!(statuses[0], format!("{}:1", runs[0].0), "c1 正常返 1");
    assert_eq!(statuses[1], format!("{}:1", runs[1].0), "c2a 正常返 1");
    assert_eq!(statuses[2], format!("{}:1", runs[2].0), "c2b 正常返 1");
    assert!(
        matches!(&runs[3].1, Ok(exit) if exit.code != EXIT_COMPLETED),
        "c3 非 1 状态码：{}",
        statuses[3]
    );
    assert_eq!(statuses[4], format!("{}:拒:GetTriggerUnit", runs[4].0));
    assert_ne!(runs[0].0, runs[1].0, "分属不同触发器");
    assert_eq!(runs[1].0, runs[2].0, "t2 两条件同触发器");
    assert_ne!(runs[3].0, runs[4].0);

    // 全局终态。
    assert_eq!(jass::read_int(&mut domain, &program, "read_a_hits"), 1);
    assert_eq!(jass::read_int(&mut domain, &program, "read_c_hits"), 1);
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_saw"),
        1,
        "条件函数内 GetTriggeringTrigger 读回触发器（ctx 槽 2 窗口）"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_a2"),
        0,
        "t2／t3 条件假→动作不执行"
    );
    assert_eq!(jass::read_int(&mut domain, &program, "read_c2a"), 1);
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_c2b"),
        1,
        "C4 跨条件全量求值（首条件假不短路次条件）"
    );
    assert_eq!(jass::read_int(&mut domain, &program, "read_c4_hits"), 1);
    assert_eq!(jass::read_int(&mut domain, &program, "read_a4_hits"), 0);
}

/// native 臂内（VM 在场）：带叶条件的 `TriggerEvaluate`＝同步嵌套 VM 调用（桥边界
/// 续体通道——E-0211 增补Z 未接项 U1 闭合，2026-12-05 BOOLEXPR-2；旧锚「在库重入
/// 协议不足→结构化拒〔锚＝CFilterFunc::eval 体〕」作废，验收全集见 `nested.rs`）；
/// 无叶条件臂内精确求值；`TriggerExecute` 增两计数且不评条件（动作经 0x15 重入
/// 排空执行）。
const SRC_IN_ARM: &str = "\
type trigger extends handle
type boolexpr extends handle
globals
    trigger gt = null
    integer c_hits = 0
    integer a_hits = 0
endglobals
function c1 takes nothing returns boolean
    set c_hits = c_hits + 1
    return true
endfunction
function a1 takes nothing returns nothing
    set a_hits = a_hits + 1
endfunction
function arm takes nothing returns nothing
    set gt = CreateTrigger()
    call TriggerAddCondition(gt, Condition(function c1))
endfunction
function in_arm_eval takes nothing returns boolean
    return TriggerEvaluate(gt)
endfunction
function arm_leaf_free takes nothing returns nothing
    local boolexpr e = null
    set e = Or(null, null)
    set gt = CreateTrigger()
    call TriggerAddCondition(gt, e)
endfunction
function eval_leaf_free takes nothing returns boolean
    return TriggerEvaluate(gt)
endfunction
function exec_in_arm takes nothing returns nothing
    local trigger t = null
    set t = CreateTrigger()
    call TriggerAddAction(t, function a1)
    call TriggerAddCondition(t, Condition(function c1))
    call TriggerExecute(t)
    set gt = t
endfunction
function read_gt takes nothing returns integer
    return GetHandleId(gt)
endfunction
function read_c_hits takes nothing returns integer
    return c_hits
endfunction
function read_a_hits takes nothing returns integer
    return a_hits
endfunction
";

#[test]
fn in_arm_leaf_evaluate_runs_leaf_and_execute_skips_conditions() {
    // 旧名 `in_arm_leaf_evaluate_is_structured_stop_and_execute_skips_conditions`
    // （锚「臂内带叶 TriggerEvaluate＝结构化拒」）已被 E-0211 增补Z C2／C6 推翻——
    // 改注并随行为更名（2026-12-05 BOOLEXPR-2，未接项 U1 闭合）。
    let out = jass::compile(SRC_IN_ARM);
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "arm");
    // 臂内带叶 TriggerEvaluate：叶同步嵌套执行、返回真值（U1 已接）。
    let exit = jass::run_fn(&mut domain, &program, "in_arm_eval");
    assert_eq!(exit.code, EXIT_COMPLETED);
    assert_eq!(exit.return_value, Some(1));
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_c_hits"),
        1,
        "条件函数同步执行一次"
    );

    // 无叶条件：臂内 TriggerEvaluate 精确求值（Or(空,空)＝假）。
    jass::run_fn(&mut domain, &program, "arm_leaf_free");
    let exit = jass::run_fn(&mut domain, &program, "eval_leaf_free");
    assert_eq!(exit.code, EXIT_COMPLETED);
    assert_eq!(exit.return_value, Some(0));

    // TriggerExecute：两计数各 ++、条件不评、动作执行。
    jass::run_fn(&mut domain, &program, "exec_in_arm");
    let t = jass::read_int(&mut domain, &program, "read_gt");
    let realm = domain.core.host.realm(t);
    assert_eq!((realm.eval_count_058(), realm.exec_count_05c()), (1, 1));
    drop(realm);
    assert_eq!(jass::read_int(&mut domain, &program, "read_a_hits"), 1);
    // c_hits 的 1 来自首段臂内 TriggerEvaluate；TriggerExecute 不再增（不评条件）。
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_c_hits"),
        1,
        "TriggerExecute 不评条件"
    );
}
