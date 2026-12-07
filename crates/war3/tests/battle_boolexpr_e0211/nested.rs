//! native 臂内同步嵌套 VM 调用（E-0211 增补Z 未接项 U1／U4 消费——桥边界续体
//! 通道）的产品 e2e：真编译 JASS 经 `TickExecDomain::run_named` 驱动。
//!
//! 口径（只取在档契约）：同步（动作 native 先于 0x15 后续指令）；叶结局
//! `EAX=(状态码==1)?出参原值:0`（C2／Z5）；短路序（子树内 And 左假／Or 左真
//! 不调右，跨条件全量——Z2／Z3）；`TriggerEvaluate` 不增计数（Z7）；槽 2／过滤槽
//! 窗口读回（C6／C7／Z6）。无 VM 在场的直调 `try_call` 仍为结构化拒
//! （`filter_stations.rs`）。
#![allow(dead_code)]

use war3::jass::EXIT_COMPLETED;
use war3::script_runtime::boot;
use war3::script_runtime::stream_vm::{NativeBridge, VmError};
use war3::script_runtime::tick_exec::TriggerJournalOp;
use war3::world_runtime::boolexpr::TriggerRealm;

use super::jass;

const SRC_EVALUATE: &str = "\
type trigger extends handle
globals
    trigger gt = null
    integer c_hits = 0
    integer c2_hits = 0
    integer saw = 0
    boolean acc = false
endglobals
function c1 takes nothing returns boolean
    set c_hits = c_hits + 1
    if GetTriggeringTrigger() == gt then
        set saw = saw + 1
    endif
    return true
endfunction
function c2 takes nothing returns boolean
    set c2_hits = c2_hits + 1
    return false
endfunction
function arm_one takes nothing returns nothing
    set gt = CreateTrigger()
    call TriggerAddCondition(gt, Condition(function c1))
endfunction
function arm_two takes nothing returns nothing
    set gt = CreateTrigger()
    call TriggerAddCondition(gt, Condition(function c1))
    call TriggerAddCondition(gt, Condition(function c2))
endfunction
function in_arm_eval takes nothing returns boolean
    return TriggerEvaluate(gt)
endfunction
function in_arm_eval_twice takes nothing returns boolean
    return TriggerEvaluate(gt) and TriggerEvaluate(gt)
endfunction
function in_arm_store takes nothing returns nothing
    set acc = TriggerEvaluate(gt)
endfunction
function read_acc takes nothing returns integer
    if acc then
        return 1
    endif
    return 0
endfunction
function read_gt takes nothing returns integer
    return GetHandleId(gt)
endfunction
function read_c_hits takes nothing returns integer
    return c_hits
endfunction
function read_c2_hits takes nothing returns integer
    return c2_hits
endfunction
function read_saw takes nothing returns integer
    return saw
endfunction
";

/// 带返回值的单函数运行（结构化失败即 panic）。
fn run_bool(domain: &mut jass::Domain, program: &jass::Prog<'_>, name: &str) -> i32 {
    match domain.run_named(program, name) {
        boot::RunOutcome::Ran {
            result: Ok(exit), ..
        } => {
            assert_eq!(exit.code, EXIT_COMPLETED, "{name}: {exit:?}");
            exit.return_value.expect("返回值")
        }
        other => panic!("{name}: {other:?}"),
    }
}

fn entry_of(program: &jass::Prog<'_>, name: &str) -> u32 {
    program
        .loaded
        .funcs
        .iter()
        .find(|f| f.name.as_deref() == Some(name))
        .unwrap_or_else(|| panic!("无函数 {name}"))
        .entry_word as u32
}

fn condition_runs(domain: &jass::Domain) -> Vec<(i32, u32, String)> {
    domain
        .core
        .trigger_journal()
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::ConditionRun {
                trigger,
                entry,
                outcome,
            } => Some((
                *trigger,
                *entry,
                match outcome {
                    Ok(exit) => format!("ok:{}", exit.code),
                    Err(VmError::NativeUnsupported { name, .. }) => format!("拒:{name}"),
                    Err(other) => format!("误:{other:?}"),
                },
            )),
            _ => None,
        })
        .collect()
}

/// 触发器两计数与 last（[0x58]／[0x5c]／[0x74]）。
fn counts(domain: &mut jass::Domain, t: i32) -> (u32, u32, i32) {
    let realm = domain.core.host.realm(t);
    (
        realm.eval_count_058(),
        realm.exec_count_05c(),
        realm.last_result_074(),
    )
}

#[test]
fn in_arm_trigger_evaluate_runs_leaf_conditions_synchronously() {
    let out = jass::compile(SRC_EVALUATE);
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "arm_one");
    let t = jass::read_int(&mut domain, &program, "read_gt");

    // 臂内 TriggerEvaluate：叶条件函数同步执行、返回真值（EAX＝AND 折算裸值）。
    assert_eq!(run_bool(&mut domain, &program, "in_arm_eval"), 1);
    assert_eq!(jass::read_int(&mut domain, &program, "read_c_hits"), 1);
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_saw"),
        1,
        "条件函数内 GetTriggeringTrigger 读回目标触发器（C6 槽 2 窗口）"
    );
    // TriggerEvaluate 不增两计数；[0x74] 写回折算裸值（Z7／E9）。
    assert_eq!(counts(&mut domain, t), (0, 0, 1));
    // 嵌套叶运行逐条落 journal（ConditionRun——与域层路径同一行形）。
    let c1 = entry_of(&program, "c1");
    assert_eq!(condition_runs(&domain), vec![(t, c1, "ok:1".to_string())]);
    // 再评一次：条件函数再跑。
    assert_eq!(run_bool(&mut domain, &program, "in_arm_eval"), 1);
    assert_eq!(jass::read_int(&mut domain, &program, "read_c_hits"), 2);
    assert_eq!(counts(&mut domain, t), (0, 0, 1));

    // 两条件（先真后假）：AND 折算假；跨条件全量求值（第二条件照跑）。
    jass::run_fn(&mut domain, &program, "arm_two");
    let t2 = jass::read_int(&mut domain, &program, "read_gt");
    assert_ne!(t, t2);
    assert_eq!(run_bool(&mut domain, &program, "in_arm_eval"), 0);
    assert_eq!(jass::read_int(&mut domain, &program, "read_c_hits"), 3);
    assert_eq!(jass::read_int(&mut domain, &program, "read_c2_hits"), 1);
    assert_eq!(counts(&mut domain, t2), (0, 0, 0));
    let c2 = entry_of(&program, "c2");
    let runs = condition_runs(&domain);
    assert_eq!(
        &runs[runs.len() - 2..],
        &[(t2, c1, "ok:1".to_string()), (t2, c2, "ok:1".to_string())],
        "两条件按入表序各跑一次"
    );

    // 复合表达式：两次臂内求值同式并存（调用方临时值跨嵌套运行保持）。
    assert_eq!(run_bool(&mut domain, &program, "in_arm_eval_twice"), 0);
    assert_eq!(jass::read_int(&mut domain, &program, "read_c_hits"), 4);
    assert_eq!(jass::read_int(&mut domain, &program, "read_c2_hits"), 2);
    // 赋值左值：同上。
    jass::run_fn(&mut domain, &program, "in_arm_store");
    assert_eq!(jass::read_int(&mut domain, &program, "read_acc"), 0);
    assert_eq!(jass::read_int(&mut domain, &program, "read_c_hits"), 5);
}

#[test]
fn in_arm_leaf_status_not_one_counts_false_and_keeps_journal_row() {
    // 条件函数运行期整除零（返回码 7）⇒ 状态码≠1⇒叶 0；条件函数内 native 结构化拒
    // ⇒ 叶 0 续评、journal 行落 Err（与域层约定②同口径）。拒面发生器＝
    // `GetTriggerUnit()`（零参：fire 事件源槽缺席〔CScriptEvent ctx 生命周期＝
    // fire 核窗口〕＝E-0263 §5 结构化拒——条件函数非事件窗恒拒；旧发生器
    // `GetTournamentScore(null)` 已落真臂〔E-0278 面③未决②定谳消费＝JGAP-Q7-W〕
    // 不再拒；更旧发生器 `DestroyTrigger` 已落延迟请求登记静默形〔E-0245 Q2＋
    // E-0292 消费 R137〕、`DestroyForce` 亦已同形翻面）。
    let src = "\
type trigger extends handle
type player extends handle
globals
    trigger gt = null
    integer zero = 0
    integer after = 0
endglobals
function cdiv takes nothing returns boolean
    return 1 / zero == 1
endfunction
function cbad takes nothing returns boolean
    call GetTriggerUnit()
    set after = after + 1
    return true
endfunction
function arm takes nothing returns nothing
    set gt = CreateTrigger()
    call TriggerAddCondition(gt, Condition(function cdiv))
    call TriggerAddCondition(gt, Condition(function cbad))
endfunction
function in_arm_eval takes nothing returns boolean
    return TriggerEvaluate(gt)
endfunction
function read_after takes nothing returns integer
    return after
endfunction
";
    let out = jass::compile(src);
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "arm");
    assert_eq!(
        run_bool(&mut domain, &program, "in_arm_eval"),
        0,
        "两叶皆计 0"
    );
    // 结构化拒叶之后的 JASS 语句不执行（该次运行中止于拒点）、次条件照评（全量求值）。
    assert_eq!(jass::read_int(&mut domain, &program, "read_after"), 0);
    let runs = condition_runs(&domain);
    assert_eq!(runs.len(), 2, "两条件各一行");
    assert!(
        runs.iter()
            .all(|r| r.2.starts_with("ok:") || r.2.starts_with("拒:")),
        "{runs:?}"
    );
    assert!(runs[0].2 == "ok:7", "整除零＝返回码 7：{}", runs[0].2);
    assert!(runs[1].2 == "拒:GetTriggerUnit", "{}", runs[1].2);
}

// ===== TriggerExecute 的 ctx 槽 2 窗口（U4）=====

const SRC_EXECUTE: &str = "type trigger extends handle
globals
    trigger gt = null
    trigger t2 = null
    integer saw1 = 0
    integer saw2 = 0
    integer inner_hits = 0
    integer closed = 0
endglobals
function act2 takes nothing returns nothing
    set inner_hits = inner_hits + 1
    if GetTriggeringTrigger() == t2 then
        set saw2 = saw2 + 1
    endif
endfunction
function act1 takes nothing returns nothing
    if GetTriggeringTrigger() == gt then
        set saw1 = saw1 + 1
    endif
    call TriggerExecute(t2)
endfunction
function act1b takes nothing returns nothing
    if GetTriggeringTrigger() == gt then
        set saw1 = saw1 + 1
    endif
endfunction
function arm takes nothing returns nothing
    set gt = CreateTrigger()
    call TriggerAddAction(gt, function act1)
    call TriggerAddAction(gt, function act1b)
    set t2 = CreateTrigger()
    call TriggerAddAction(t2, function act2)
endfunction
function exec_outer takes nothing returns nothing
    call TriggerExecute(gt)
    if GetTriggeringTrigger() != gt then
        set closed = closed + 1
    endif
endfunction
function read_gt takes nothing returns integer
    return GetHandleId(gt)
endfunction
function read_t2 takes nothing returns integer
    return GetHandleId(t2)
endfunction
function read_saw1 takes nothing returns integer
    return saw1
endfunction
function read_saw2 takes nothing returns integer
    return saw2
endfunction
function read_inner takes nothing returns integer
    return inner_hits
endfunction
function read_closed takes nothing returns integer
    return closed
endfunction
";

#[test]
fn trigger_execute_actions_see_slot2_window_and_nesting_restores() {
    // TriggerExecute＝压槽 2→计数++→动作环→弹槽 2（C6／Z7）：动作内
    // GetTriggeringTrigger 读回本触发器；嵌套 TriggerExecute(t2) 的动作读回 t2、
    // 返回后外层余下动作回到 gt；环后窗口收口。
    let out = jass::compile(SRC_EXECUTE);
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "arm");
    jass::run_fn(&mut domain, &program, "exec_outer");
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_saw1"),
        2,
        "外层两动作各读回 gt"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_inner"),
        1,
        "内层动作一次"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_saw2"),
        1,
        "内层动作读回 t2"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_closed"),
        1,
        "环后槽 2 复原"
    );
    let gt = jass::read_int(&mut domain, &program, "read_gt");
    let t2 = jass::read_int(&mut domain, &program, "read_t2");
    assert_eq!(
        counts(&mut domain, gt),
        (1, 1, 0),
        "TriggerExecute 两计数各 ++、不评条件"
    );
    assert_eq!(counts(&mut domain, t2), (1, 1, 0));
}

// ===== 槽 2 窗口不外泄（结构化停／嵌套环中止后复原）=====

const SRC_LEAK: &str = "type trigger extends handle
globals
    trigger gt = null
    trigger t2 = null
    trigger seen = null
    integer zero = 0
    integer inner_hits = 0
endglobals
function act_bad takes nothing returns nothing
    set inner_hits = inner_hits + 1
    set zero = 1 / zero
endfunction
function c_leaf takes nothing returns boolean
    call TriggerExecute(t2)
    return true
endfunction
function arm_null takes nothing returns nothing
    set gt = CreateTrigger()
    call TriggerAddCondition(gt, Condition(null))
endfunction
function arm_leaf_exec takes nothing returns nothing
    set gt = CreateTrigger()
    call TriggerAddCondition(gt, Condition(function c_leaf))
    set t2 = CreateTrigger()
    call TriggerAddAction(t2, function act_bad)
endfunction
function eval_gt takes nothing returns boolean
    return TriggerEvaluate(gt)
endfunction
function top_seen takes nothing returns nothing
    set seen = GetTriggeringTrigger()
endfunction
function read_seen takes nothing returns integer
    return GetHandleId(seen)
endfunction
function read_gt takes nothing returns integer
    return GetHandleId(gt)
endfunction
function read_t2 takes nothing returns integer
    return GetHandleId(t2)
endfunction
function read_inner takes nothing returns integer
    return inner_hits
endfunction
";

#[test]
fn in_arm_null_code_leaf_counts_zero_window_clean() {
    // U2 定谳（Z-2§1 F2／C9——2026-12-06 改锚；旧名
    // in_arm_structured_stop_closes_slot2_window 的「结构化停」作废）：
    // `Condition(null)` 叶＝InnerCodeEmpty 计 0、不调 VM（无 ConditionRun 行）——
    // TriggerEvaluate 正常返回假、槽 2 窗照常收口。
    let out = jass::compile(SRC_LEAK);
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "top_seen");
    let before = jass::read_int(&mut domain, &program, "read_seen");
    jass::run_fn(&mut domain, &program, "arm_null");
    let gt = jass::read_int(&mut domain, &program, "read_gt");
    assert_eq!(
        run_bool(&mut domain, &program, "eval_gt"),
        0,
        "空码叶计 0（偏差①）——非停（停前 gt={gt}）"
    );
    jass::run_fn(&mut domain, &program, "top_seen");
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_seen"),
        before,
        "求值窗照常收口（停前 gt={gt}）"
    );
    assert!(
        condition_runs(&domain).is_empty(),
        "空码叶不调 VM＝无 journal 行"
    );
}

#[test]
fn nested_action_ring_abort_inside_leaf_leaves_no_stale_state() {
    // 叶条件函数内 TriggerExecute 的动作运行期出错（整除零）：该嵌套环中止、叶结局
    // 吸收为 0 续评；其内层批／窗一并清——随后的臂内求值与 TriggerExecute 窗口照常。
    let src = SRC_LEAK;
    let out = jass::compile(src);
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "arm_leaf_exec");
    let gt = jass::read_int(&mut domain, &program, "read_gt");
    let t2 = jass::read_int(&mut domain, &program, "read_t2");
    // 臂内求值：叶内 TriggerExecute(t2) 的动作跑到出错点即止（整除零＝返回码 7）；
    // 动作环非 1 中止外层叶运行（0x15 重入排空既有规则）⇒ 叶同码收场⇒状态码≠1
    // ⇒ 叶 0 ⇒ AND 假。
    assert_eq!(run_bool(&mut domain, &program, "eval_gt"), 0);
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_inner"),
        1,
        "动作跑到出错点一次"
    );
    let runs = condition_runs(&domain);
    assert_eq!(
        runs,
        vec![(gt, entry_of(&program, "c_leaf"), "ok:7".to_string())],
        "叶结局一行（状态码 7）"
    );
    assert_eq!(counts(&mut domain, t2).1, 1, "内层 TriggerExecute 计数一次");
    jass::run_fn(&mut domain, &program, "top_seen");
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_seen"),
        0,
        "全部窗口收口"
    );
}

// ===== 枚举站含叶过滤：逐候选同步调码（E-0211 增补Z C7／Z6——U1 的枚举面）=====

const TYPES: &str = "type group extends handle
type unit extends handle
type player extends handle
type rect extends handle
type force extends handle
type item extends handle
type destructable extends handle
";

const SRC_GROUP: &str = "
globals
    group g = null
    group g2 = null
    group g3 = null
    unit u_near = null
    unit u_far = null
    unit u_out = null
    integer hits = 0
    integer bumps = 0
    integer inner_hits = 0
    integer saw_far = 0
    integer null_filter_unit = 0
    rect r = null
endglobals
function keep_far takes nothing returns boolean
    set hits = hits + 1
    if GetFilterUnit() == null then
        set null_filter_unit = null_filter_unit + 1
    endif
    if GetFilterUnit() == u_far then
        set saw_far = saw_far + 1
        return true
    endif
    return false
endfunction
function ret_false takes nothing returns boolean
    set hits = hits + 1
    return false
endfunction
function bump takes nothing returns boolean
    set bumps = bumps + 1
    return true
endfunction
function inner_filter takes nothing returns boolean
    set inner_hits = inner_hits + 1
    return GetFilterUnit() == u_far
endfunction
function outer_filter takes nothing returns boolean
    set hits = hits + 1
    call GroupEnumUnitsInRange(g2, 0.0, 0.0, 500.0, Filter(function inner_filter))
    return GetFilterUnit() == u_far
endfunction
function setup takes nothing returns nothing
    set g = CreateGroup()
    set g2 = CreateGroup()
    set u_near = CreateUnit(Player(0), 'hfoo', 100.0, 0.0, 270.0)
    set u_far = CreateUnit(Player(0), 'hfoo', 400.0, 0.0, 270.0)
    set u_out = CreateUnit(Player(0), 'hfoo', 900.0, 0.0, 270.0)
    set r = Rect(0.0, -10.0, 500.0, 10.0)
endfunction
function enum_range takes nothing returns nothing
    call GroupEnumUnitsInRange(g, 0.0, 0.0, 500.0, Filter(function keep_far))
endfunction
function enum_range_loc takes nothing returns nothing
    call GroupEnumUnitsInRangeOfLoc(g, Location(0.0, 0.0), 500.0, Filter(function keep_far))
endfunction
function enum_rect takes nothing returns nothing
    call GroupEnumUnitsInRect(g, r, Filter(function keep_far))
endfunction
function enum_type takes nothing returns nothing
    call GroupEnumUnitsOfType(g, \"hfoo\", Filter(function keep_far))
endfunction
function enum_of_player takes nothing returns nothing
    call GroupEnumUnitsOfPlayer(g, Player(0), Filter(function keep_far))
endfunction
function enum_range_counted takes nothing returns nothing
    set g3 = CreateGroup()
    call GroupEnumUnitsInRangeCounted(g3, 0.0, 0.0, 500.0, Filter(function keep_far), 1)
endfunction
function enum_rect_counted takes nothing returns nothing
    set g3 = CreateGroup()
    call GroupEnumUnitsInRectCounted(g3, r, Filter(function keep_far), 1)
endfunction
function enum_type_counted takes nothing returns nothing
    set g3 = CreateGroup()
    call GroupEnumUnitsOfTypeCounted(g3, \"hfoo\", Filter(function keep_far), 1)
endfunction
function enum_loc_counted takes nothing returns nothing
    set g3 = CreateGroup()
    call GroupEnumUnitsInRangeOfLocCounted(g3, Location(0.0, 0.0), 500.0, Filter(function keep_far), 1)
endfunction
function enum_range_counted_again takes nothing returns nothing
    call GroupEnumUnitsInRangeCounted(g3, 0.0, 0.0, 500.0, Filter(function keep_far), 1)
endfunction
function enum_short takes nothing returns nothing
    call GroupEnumUnitsInRange(g, 0.0, 0.0, 500.0, And(Condition(function ret_false), Filter(function bump)))
endfunction
function enum_nested takes nothing returns nothing
    call GroupEnumUnitsInRange(g, 0.0, 0.0, 500.0, Filter(function outer_filter))
endfunction
function read_u_near takes nothing returns integer
    return GetHandleId(u_near)
endfunction
function enum_selected takes nothing returns nothing
    call GroupEnumUnitsSelected(g, Player(0), Filter(function keep_far))
endfunction
function read_g takes nothing returns integer
    return GetHandleId(g)
endfunction
function read_g2 takes nothing returns integer
    return GetHandleId(g2)
endfunction
function read_g3 takes nothing returns integer
    return GetHandleId(g3)
endfunction
function read_hits takes nothing returns integer
    return hits
endfunction
function read_bumps takes nothing returns integer
    return bumps
endfunction
function read_inner_hits takes nothing returns integer
    return inner_hits
endfunction
function read_saw_far takes nothing returns integer
    return saw_far
endfunction
function read_null_filter_unit takes nothing returns integer
    return null_filter_unit
endfunction
function read_u_far takes nothing returns integer
    return GetHandleId(u_far)
endfunction
function read_filter_unit takes nothing returns integer
    return GetHandleId(GetFilterUnit())
endfunction
";

fn group_members(domain: &mut jass::Domain, program: &jass::Prog<'_>, which: &str) -> Vec<i32> {
    let g = jass::read_int(domain, program, which);
    domain
        .core
        .groups()
        .get(&g)
        .map(|r| r.members.clone())
        .unwrap_or_default()
}

fn leaf_runs(domain: &jass::Domain, entry: u32) -> usize {
    domain
        .core
        .trigger_journal()
        .iter()
        .filter(|e| {
            matches!(
                &e.op,
                TriggerJournalOp::ConditionRun {
                    trigger: 0,
                    entry: e_entry,
                    outcome: Ok(_),
                } if *e_entry == entry
            )
        })
        .count()
}

#[test]
fn group_enum_leaf_filter_runs_per_candidate() {
    // 含叶过滤式：逐候选压槽 7 同步调 JASS 过滤函数（非一次性判定）——候选集外的
    // 单位不调过滤；过滤函数内 GetFilterUnit 读回当前候选；假件不入组。
    let out = jass::compile(&format!("{TYPES}{SRC_GROUP}"));
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    domain.core.typed_unit_name_register("hfoo", 0x6866_6f6f);
    jass::run_fn(&mut domain, &program, "setup");
    let u_far = jass::read_int(&mut domain, &program, "read_u_far");
    let keep_far = entry_of(&program, "keep_far");

    // 九站逐一：空间门站（半径／矩形）过滤函数恰调 2 次（near＋far；out 不在候选
    // 集）；类型站／玩家站无空间门＝3 次（含 out）；留集恒＝[far]（`*Counted` 上限 1）。
    let stations = [
        ("enum_range", 2, "read_g"),
        ("enum_range_loc", 2, "read_g"),
        ("enum_rect", 2, "read_g"),
        ("enum_type", 3, "read_g"),
        ("enum_of_player", 3, "read_g"),
        // `*Counted` 四站各自新组（去重基线空）。
        ("enum_range_counted", 2, "read_g3"),
        ("enum_rect_counted", 2, "read_g3"),
        // 上限 1：far 入账后 out 即止（先判上限早退——过滤不调）。
        ("enum_type_counted", 2, "read_g3"),
        ("enum_loc_counted", 2, "read_g3"),
    ];
    let mut total: usize = 0;
    for (run, calls, which) in stations.iter() {
        let before = jass::read_int(&mut domain, &program, "read_hits");
        jass::run_fn(&mut domain, &program, run);
        let after = jass::read_int(&mut domain, &program, "read_hits");
        assert_eq!(after - before, *calls, "{run}: 过滤函数逐候选各调一次");
        assert_eq!(
            group_members(&mut domain, &program, which),
            vec![u_far],
            "{run}: 留集＝[far]"
        );
        total += *calls as usize;
        assert_eq!(
            leaf_runs(&domain, keep_far),
            total,
            "{run}: 过滤叶逐条落 journal（trigger=0）"
        );
        assert_eq!(
            jass::read_int(&mut domain, &program, "read_null_filter_unit"),
            0,
            "{run}: 过滤函数内 GetFilterUnit 非空（槽 7 已压）"
        );
        assert_eq!(
            jass::read_int(&mut domain, &program, "read_filter_unit"),
            0,
            "{run}: 环后槽 7 复原"
        );
    }
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_saw_far"),
        stations.len() as i32,
        "每站 far 恰被收录一次（*Counted 上限 1 不截 far：near 先出局）"
    );

    // `*Counted` 去重：同组再枚举——既有成员 [far] 为去重基线，far 命中不入计数、
    // 组内容不变；过滤仍逐候选调。
    let before = jass::read_int(&mut domain, &program, "read_hits");
    jass::run_fn(&mut domain, &program, "enum_range_counted_again");
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_hits") - before,
        2
    );
    assert_eq!(
        group_members(&mut domain, &program, "read_g3"),
        vec![u_far],
        "去重不重复入组"
    );

    // `GroupEnumUnitsSelected`：本地玩家（槽 0）同步选表两件→逐候选过滤→留 [far]
    // （选表经模型直种——`SelectUnit` 的可选旗门属单位类型数据面，不在本测面）。
    let u_near = jass::read_int(&mut domain, &program, "read_u_near");
    for u in [u_near, u_far] {
        domain
            .core
            .misc_ui_flow_mut()
            .selection
            .select_unit(0, u, true, true, true);
    }
    let before = jass::read_int(&mut domain, &program, "read_hits");
    jass::run_fn(&mut domain, &program, "enum_selected");
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_hits") - before,
        2,
        "Selected 两候选"
    );
    assert_eq!(group_members(&mut domain, &program, "read_g"), vec![u_far]);
}

#[test]
fn group_enum_leaf_filter_short_circuit_skips_right_leaf() {
    // And(假叶, 叶)：左假短路——右叶零调用（Z2 同序作用于逐候选过滤）；组重建为空。
    let out = jass::compile(&format!("{TYPES}{SRC_GROUP}"));
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    domain.core.typed_unit_name_register("hfoo", 0x6866_6f6f);
    jass::run_fn(&mut domain, &program, "setup");
    jass::run_fn(&mut domain, &program, "enum_short");
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_hits"),
        2,
        "左叶逐候选各调一次"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_bumps"),
        0,
        "右叶零调用（短路）"
    );
    assert!(
        group_members(&mut domain, &program, "read_g").is_empty(),
        "留集空"
    );
}

#[test]
fn group_enum_leaf_filter_nested_depth_two_restores_filter_slot() {
    // 过滤函数内再调含叶枚举（深度 2）：内层逐候选调码；内层环收口后外层槽 7 复原
    // （外层过滤函数的返回值读回的仍是外层候选）。
    let out = jass::compile(&format!("{TYPES}{SRC_GROUP}"));
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    domain.core.typed_unit_name_register("hfoo", 0x6866_6f6f);
    jass::run_fn(&mut domain, &program, "setup");
    let u_far = jass::read_int(&mut domain, &program, "read_u_far");
    jass::run_fn(&mut domain, &program, "enum_nested");
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_hits"),
        2,
        "外层过滤两候选"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_inner_hits"),
        4,
        "内层过滤 2×2"
    );
    assert_eq!(
        group_members(&mut domain, &program, "read_g2"),
        vec![u_far],
        "内层留集"
    );
    assert_eq!(
        group_members(&mut domain, &program, "read_g"),
        vec![u_far],
        "外层留集"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_filter_unit"),
        0,
        "槽 7 全部复原"
    );
}

const SRC_FORCE: &str = "
globals
    force ff = null
    integer hits = 0
    integer seen_null = 0
endglobals
function keep_even takes nothing returns boolean
    set hits = hits + 1
    if GetFilterPlayer() == null then
        set seen_null = seen_null + 1
    endif
    return GetPlayerId(GetFilterPlayer()) == 0 or GetPlayerId(GetFilterPlayer()) == 2
endfunction
function keep_odd takes nothing returns boolean
    set hits = hits + 1
    return GetPlayerId(GetFilterPlayer()) == 1 or GetPlayerId(GetFilterPlayer()) == 3
endfunction
function setup takes nothing returns nothing
    set ff = CreateForce()
endfunction
function enum_players takes nothing returns nothing
    call ForceEnumPlayers(ff, Filter(function keep_even))
endfunction
function enum_counted takes nothing returns nothing
    call ForceEnumPlayersCounted(ff, Filter(function keep_even), 2)
endfunction
function enum_counted_one takes nothing returns nothing
    call ForceEnumPlayersCounted(ff, Filter(function keep_odd), 1)
endfunction
function enum_allies takes nothing returns nothing
    call ForceEnumAllies(ff, Filter(function keep_even), Player(0))
endfunction
function enum_allies_null takes nothing returns nothing
    call ForceEnumAllies(ff, null, Player(0))
endfunction
function enum_enemies takes nothing returns nothing
    call ForceEnumEnemies(ff, Filter(function keep_odd), Player(0))
endfunction
function enum_enemies_null takes nothing returns nothing
    call ForceEnumEnemies(ff, null, Player(0))
endfunction
function read_ff takes nothing returns integer
    return GetHandleId(ff)
endfunction
function read_hits takes nothing returns integer
    return hits
endfunction
function read_seen_null takes nothing returns integer
    return seen_null
endfunction
function read_filter_player takes nothing returns integer
    return GetHandleId(GetFilterPlayer())
endfunction
";

/// 掩码经 `IsPlayerInForce` 逐槽读回（0..16）。
fn force_mask(domain: &mut jass::Domain, f: i32) -> u32 {
    let mut mask = 0u32;
    for cand in 0..16 {
        let v = domain
            .core
            .try_call(
                "IsPlayerInForce",
                &[
                    jass::handle(war3::script_runtime::tick_exec::PLAYER_HANDLE_BASE + cand),
                    jass::handle(f),
                ],
            )
            .expect("IsPlayerInForce")
            .value;
        if v != 0 {
            mask |= 1 << cand;
        }
    }
    mask
}

fn force_count(domain: &mut jass::Domain, f: i32) -> u32 {
    domain
        .core
        .player_trig_geom()
        .players
        .force_counts
        .get(&f)
        .copied()
        .unwrap_or(0)
}

#[test]
fn force_enum_leaf_filters_run_per_candidate() {
    // 力枚举四站：逐候选压槽 8 同步调 JASS 过滤函数（GetFilterPlayer 读回候选玩家）；
    // 上限／槽状态门在前（不调过滤）；Allies／Enemies 的联盟门在过滤之后。
    let out = jass::compile(&format!("{TYPES}{SRC_FORCE}"));
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "setup");
    for slot in [0, 1, 2, 3] {
        domain.core.map_host_mut().slot_states.insert(slot, 1);
    }
    let f = jass::read_int(&mut domain, &program, "read_ff");

    // ForceEnumPlayers：四槽各调一次；留偶数槽。
    jass::run_fn(&mut domain, &program, "enum_players");
    assert_eq!(jass::read_int(&mut domain, &program, "read_hits"), 4);
    assert_eq!(force_mask(&mut domain, f), 0b0101);
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_seen_null"),
        0,
        "槽 8 已压"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_filter_player"),
        0,
        "环后槽 8 复原"
    );

    // Counted(limit 2)：偶数槽 {0,2} 恰两枚、计数 2；limit 1＋奇数槽＝{1}。
    jass::run_fn(&mut domain, &program, "enum_counted");
    assert_eq!(force_mask(&mut domain, f), 0b0101);
    assert_eq!(force_count(&mut domain, f), 2);
    let before = jass::read_int(&mut domain, &program, "read_hits");
    jass::run_fn(&mut domain, &program, "enum_counted_one");
    assert_eq!(force_mask(&mut domain, f), 0b0010);
    assert_eq!(force_count(&mut domain, f), 1);
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_hits") - before,
        2,
        "上限 1：首候选（槽 0）假后槽 1 真即止——槽 2／3 不调过滤"
    );

    // Allies／Enemies：过滤先于联盟门——留集＝null 过滤基线 ∩ 过滤留集。
    jass::run_fn(&mut domain, &program, "enum_allies_null");
    let allies = force_mask(&mut domain, f);
    jass::run_fn(&mut domain, &program, "enum_allies");
    assert_eq!(force_mask(&mut domain, f), allies & 0b0101);
    assert_eq!(force_count(&mut domain, f), (allies & 0b0101).count_ones());
    jass::run_fn(&mut domain, &program, "enum_enemies_null");
    let enemies = force_mask(&mut domain, f);
    jass::run_fn(&mut domain, &program, "enum_enemies");
    assert_eq!(force_mask(&mut domain, f), enemies & 0b1010);
    assert_eq!(force_count(&mut domain, f), (enemies & 0b1010).count_ones());
}

const SRC_THINGS: &str = "
globals
    rect r = null
    item it_a = null
    item it_b = null
    integer hits = 0
    integer acts = 0
    integer enum_eq_filter = 0
    item last_item = null
    destructable d_a = null
    destructable d_b = null
    integer d_acts = 0
endglobals
function item_filter takes nothing returns boolean
    set hits = hits + 1
    return GetFilterItem() == it_b
endfunction
function item_act takes nothing returns nothing
    set acts = acts + 1
    if GetFilterItem() == GetEnumItem() then
        set enum_eq_filter = enum_eq_filter + 1
    endif
    set last_item = GetEnumItem()
endfunction
function d_filter takes nothing returns boolean
    set hits = hits + 1
    return GetFilterDestructable() == d_a
endfunction
function d_act takes nothing returns nothing
    set d_acts = d_acts + 1
endfunction
function setup takes nothing returns nothing
    set r = Rect(0.0, 0.0, 10.0, 10.0)
    set it_a = CreateItem('king', 1.0, 1.0)
    set it_b = CreateItem('king', 2.0, 2.0)
    set d_a = CreateDeadDestructableZ('ltlt', 3.0, 3.0, 0.0, 0.0, 1.0, 0)
    set d_b = CreateDeadDestructableZ('ltlt', 4.0, 4.0, 0.0, 0.0, 1.0, 0)
endfunction
function enum_items_null takes nothing returns nothing
    call EnumItemsInRect(r, null, function item_act)
endfunction
function enum_items_leaf takes nothing returns nothing
    call EnumItemsInRect(r, Filter(function item_filter), function item_act)
endfunction
function enum_items_noact takes nothing returns nothing
    call EnumItemsInRect(r, Filter(function item_filter), null)
endfunction
function enum_dest_leaf takes nothing returns nothing
    call EnumDestructablesInRect(r, Filter(function d_filter), function d_act)
endfunction
function read_acts takes nothing returns integer
    return acts
endfunction
function read_hits takes nothing returns integer
    return hits
endfunction
function read_enum_eq_filter takes nothing returns integer
    return enum_eq_filter
endfunction
function read_last_item takes nothing returns integer
    return GetHandleId(last_item)
endfunction
function read_it_b takes nothing returns integer
    return GetHandleId(it_b)
endfunction
function read_d_acts takes nothing returns integer
    return d_acts
endfunction
function read_filter_item takes nothing returns integer
    return GetHandleId(GetFilterItem())
endfunction
function read_enum_item takes nothing returns integer
    return GetHandleId(GetEnumItem())
endfunction
function read_filter_dest takes nothing returns integer
    return GetHandleId(GetFilterDestructable())
endfunction
function read_enum_dest takes nothing returns integer
    return GetHandleId(GetEnumDestructable())
endfunction
";

fn action_runs(domain: &jass::Domain, entry: u32) -> usize {
    domain
        .core
        .trigger_journal()
        .iter()
        .filter(|e| {
            matches!(
                &e.op,
                TriggerJournalOp::ActionRun {
                    entry: e_entry,
                    outcome: Ok(_),
                } if *e_entry == entry
            )
        })
        .count()
}

#[test]
fn item_and_destructable_enum_callback_runs_synchronously() {
    // EnumItemsInRect／EnumDestructablesInRect（VM 在场）：回调同步执行——逐件压过滤
    // 槽→过滤（含叶同步调码）→过且有动作压枚举槽→动作→弹枚举槽→弹过滤槽
    // （E-0309 增补五 事实四／E-0324 D2）；不登记计划；环后槽复原。
    let out = jass::compile(&format!("{TYPES}{SRC_THINGS}"));
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "setup");
    let it_b = jass::read_int(&mut domain, &program, "read_it_b");
    let item_act = entry_of(&program, "item_act");
    let d_act = entry_of(&program, "d_act");

    // null 过滤＋动作：两件各跑一次动作；动作内两槽读回当前件。
    jass::run_fn(&mut domain, &program, "enum_items_null");
    assert_eq!(jass::read_int(&mut domain, &program, "read_acts"), 2);
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_enum_eq_filter"),
        2
    );
    assert_eq!(
        action_runs(&domain, item_act),
        2,
        "逐件动作落 journal（ActionRun）"
    );

    // 含叶过滤：两件各调一次过滤；只留 it_b——动作只跑一件；不登记计划。
    let before = jass::read_int(&mut domain, &program, "read_acts");
    jass::run_fn(&mut domain, &program, "enum_items_leaf");
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_hits"),
        2,
        "逐件过滤"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_acts"),
        before + 1,
        "不过件不跑动作"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_last_item"),
        it_b
    );
    assert!(
        domain
            .core
            .domain_tables_ref()
            .item_enum
            .enum_plans
            .is_empty(),
        "VM 在场不登记计划"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_filter_item"),
        0,
        "槽 0xe 复原"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_enum_item"),
        0,
        "槽 0xd 复原"
    );

    // 动作为 null：过滤照跑、不压枚举槽。
    let before = jass::read_int(&mut domain, &program, "read_acts");
    jass::run_fn(&mut domain, &program, "enum_items_noact");
    assert_eq!(jass::read_int(&mut domain, &program, "read_acts"), before);

    // 可破坏物：同形（槽 9／0xc）。
    jass::run_fn(&mut domain, &program, "enum_dest_leaf");
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_d_acts"),
        1,
        "只留 d_a"
    );
    assert_eq!(action_runs(&domain, d_act), 1);
    assert!(
        domain.core.doodad_audio().events.enum_plans.is_empty(),
        "VM 在场不登记计划"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_filter_dest"),
        0,
        "槽 9 复原"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_enum_dest"),
        0,
        "槽 0xc 复原"
    );
}

// ===== 臂内 fire 两站（E-0211 增补Z U1——条件叶同步调码；C6 槽 2 窗口）=====

const SRC_FIRE: &str = "type trigger extends handle
type player extends handle
globals
    trigger gt = null
    trigger g2 = null
    integer c_hits = 0
    integer saw_cond = 0
    integer a_hits = 0
    integer saw_act = 0
    integer order = 0
endglobals
function cond takes nothing returns boolean
    set c_hits = c_hits + 1
    if GetTriggeringTrigger() == gt then
        set saw_cond = saw_cond + 1
    endif
    set order = order * 10 + 1
    return true
endfunction
function cond_false takes nothing returns boolean
    set c_hits = c_hits + 1
    set order = order * 10 + 2
    return false
endfunction
function act takes nothing returns nothing
    set a_hits = a_hits + 1
    if GetTriggeringTrigger() == gt then
        set saw_act = saw_act + 1
    endif
    set order = order * 10 + 3
endfunction
function act2 takes nothing returns nothing
    set order = order * 10 + 4
endfunction
function setup_defeat takes nothing returns nothing
    set gt = CreateTrigger()
    call TriggerRegisterPlayerEvent(gt, Player(1), 13)
    call TriggerAddCondition(gt, Condition(function cond))
    call TriggerAddAction(gt, function act)
endfunction
function add_second takes nothing returns nothing
    set g2 = CreateTrigger()
    call TriggerRegisterPlayerEvent(g2, Player(1), 13)
    call TriggerAddCondition(g2, Condition(function cond_false))
    call TriggerAddAction(g2, function act2)
endfunction
function setup_null_cond takes nothing returns nothing
    set gt = CreateTrigger()
    call TriggerRegisterPlayerEvent(gt, Player(1), 13)
    call TriggerAddCondition(gt, Condition(null))
    call TriggerAddAction(gt, function act)
endfunction
function fire_defeat takes nothing returns nothing
    call RemovePlayer(Player(1), 1)
    set order = order * 10 + 5
endfunction
function setup_state takes nothing returns nothing
    set gt = CreateTrigger()
    call TriggerRegisterGameStateEvent(gt, 0, 3, 5.0)
    call TriggerAddCondition(gt, Condition(function cond))
    call TriggerAddAction(gt, function act)
endfunction
function fire_state takes nothing returns nothing
    call SetIntegerGameState(0, 5)
    set order = order * 10 + 5
endfunction
function read_gt takes nothing returns integer
    return GetHandleId(gt)
endfunction
function read_g2 takes nothing returns integer
    return GetHandleId(g2)
endfunction
function read_c_hits takes nothing returns integer
    return c_hits
endfunction
function read_saw_cond takes nothing returns integer
    return saw_cond
endfunction
function read_a_hits takes nothing returns integer
    return a_hits
endfunction
function read_saw_act takes nothing returns integer
    return saw_act
endfunction
function read_order takes nothing returns integer
    return order
endfunction
";

/// journal 内 `Dispatched` 行：(触发器, 键, 点火通过)。
fn dispatched(domain: &jass::Domain) -> Vec<(i32, u32, bool)> {
    domain
        .core
        .trigger_journal()
        .iter()
        .filter_map(|e| match &e.op {
            TriggerJournalOp::Dispatched { trigger, key, outcome } => Some((
                *trigger,
                *key,
                matches!(outcome, war3::script_runtime::trigger_events::DispatchOutcome::Fired(r) if r.eval_passed),
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn in_arm_fire_remove_player_runs_leaf_condition_then_action_ring() {
    // RemovePlayer 臂内 fire（VM 在场）：带叶条件的触发器——条件函数同步运行（槽 2
    // 窗口＝目标触发器）、真则动作在 0x15 尾执行（动作内槽 2 同窗）；分发站余下
    // 目标照序评估（假条件不排动作）；站的收尾（槽态=2）在全部目标后落定。
    let out = jass::compile(SRC_FIRE);
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "setup_defeat");
    jass::run_fn(&mut domain, &program, "add_second");
    domain.core.map_host_mut().slot_states.insert(1, 1);
    let gt = jass::read_int(&mut domain, &program, "read_gt");
    let g2 = jass::read_int(&mut domain, &program, "read_g2");

    jass::run_fn(&mut domain, &program, "fire_defeat");
    // 序：gt 条件(1)→g2 条件(2)→gt 动作(3，0x15 尾)→native 后续语句(5)。
    assert_eq!(jass::read_int(&mut domain, &program, "read_order"), 1235);
    assert_eq!(jass::read_int(&mut domain, &program, "read_c_hits"), 2);
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_saw_cond"),
        1,
        "条件函数内槽 2＝gt"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_a_hits"),
        1,
        "假条件不排动作"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_saw_act"),
        1,
        "动作内槽 2＝gt"
    );
    assert_eq!(
        dispatched(&domain),
        vec![
            (
                gt,
                war3::script_runtime::trigger_events::KEY_PLAYER_DEFEAT,
                true
            ),
            (
                g2,
                war3::script_runtime::trigger_events::KEY_PLAYER_DEFEAT,
                false
            ),
        ],
        "逐目标落 Dispatched（注册序；假条件＝Fired 未通过）"
    );
    assert_eq!(
        counts(&mut domain, gt),
        (1, 1, 1),
        "fire：[0x58]++ 先行、过则 [0x5c]++、last=raw"
    );
    assert_eq!(
        domain.core.map_host().slot_states.get(&1).copied(),
        Some(2),
        "站收尾（容器+0x270=2）在全部目标后"
    );
}

#[test]
fn in_arm_fire_null_code_condition_counts_zero_not_blocked() {
    // U2 定谳在 fire 面（Z-2§1 F2／C9——2026-12-06 改锚；旧名
    // in_arm_fire_null_code_condition_is_dispatch_outcome_not_native_stop 的
    // 「Dispatched{EvalBlocked}」作废）：`Condition(null)` 叶计 0 → 聚合假 →
    // Fired 未通过（非 EvalBlocked、非 native 级停）——动作不排、站照常收尾。
    let out = jass::compile(SRC_FIRE);
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "setup_null_cond");
    domain.core.map_host_mut().slot_states.insert(1, 1);
    let gt = jass::read_int(&mut domain, &program, "read_gt");

    jass::run_fn(&mut domain, &program, "fire_defeat");
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_order"),
        5,
        "native 后续语句照跑"
    );
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_a_hits"),
        0,
        "聚合假＝动作不排"
    );
    assert!(
        domain.core.trigger_journal().iter().any(|e| matches!(
            &e.op,
            TriggerJournalOp::Dispatched {
                trigger: t,
                outcome: war3::script_runtime::trigger_events::DispatchOutcome::Fired(r),
                ..
            } if *t == gt && !r.eval_passed
        )),
        "空码叶计 0＝该目标 Fired 未通过（非 EvalBlocked）"
    );
    assert!(
        !domain.core.trigger_journal().iter().any(|e| matches!(
            &e.op,
            TriggerJournalOp::Dispatched {
                trigger: t,
                outcome: war3::script_runtime::trigger_events::DispatchOutcome::EvalBlocked { .. },
                ..
            } if *t == gt
        )),
        "无 EvalBlocked 行（C9 改锚）"
    );
    assert_eq!(
        counts(&mut domain, gt),
        (1, 0, 0),
        "点火头 ++ 先行、聚合假不排执行、last=raw=0"
    );
    assert_eq!(domain.core.map_host().slot_states.get(&1).copied(), Some(2));
}

#[test]
fn in_arm_fire_game_state_write_watch_runs_leaf_condition() {
    // SetIntegerGameState 整数线二段（差报→notify→比较核→分发站）在 VM 在场：带叶
    // 条件同步求值、真则动作在 0x15 尾执行。
    let out = jass::compile(SRC_FIRE);
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "setup_state");
    let gt = jass::read_int(&mut domain, &program, "read_gt");

    jass::run_fn(&mut domain, &program, "fire_state");
    assert_eq!(jass::read_int(&mut domain, &program, "read_order"), 135);
    assert_eq!(jass::read_int(&mut domain, &program, "read_saw_cond"), 1);
    assert_eq!(jass::read_int(&mut domain, &program, "read_a_hits"), 1);
    assert_eq!(
        dispatched(&domain),
        vec![(
            gt,
            war3::script_runtime::variable_events::KEY_STATE_EVENT_SECOND_STAGE,
            true
        )]
    );
    assert_eq!(counts(&mut domain, gt).1, 1);
    // 同值再写＝零差报零通知（值变化门不变）。
    jass::run_fn(&mut domain, &program, "fire_state");
    assert_eq!(jass::read_int(&mut domain, &program, "read_order"), 1355);
}
