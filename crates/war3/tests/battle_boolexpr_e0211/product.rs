//! 产品触发器域契约验收（`TriggerHost`+`trigger_events`+`tick_exec` 桥）：
//! C1 对象模型、C2 叶门（宿主层无 VM 在场＝结构化停；U2 沿留）、C6 入口计数、C7 枚举过滤、
//! C8 类型级 kind 源，以及 §E9 fire 向量经产品分发站对拍。
#![allow(dead_code)]

use war3::jass::slot_kind;
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::{TickExecCore, TickExecDomain, TriggerJournalOp};
use war3::script_runtime::trigger_events::{
    dispatch as dispatch_host, dispatch_in, DispatchOutcome, EvalInput, KEY_TIMER_EVENT,
};
use war3::script_runtime::trigger_host::{BoolExpr, LeafReadings, TrigObj, TriggerHost};
use war3::world_runtime::boolexpr::{self as bx, ExprNode, TriggerKindSource, TriggerRealm};

use super::{e9_fire, emu_text, native_bodies, native_table_body, natives_text, static_text};

fn slot(h: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: h,
    }
}

/// 经触发器域 native 取句柄返回值（拒／非本域名皆视为失败）。
fn call(host: &mut TriggerHost, name: &str, args: &[i32]) -> i32 {
    let args: Vec<Slot> = args.iter().map(|v| slot(*v)).collect();
    host.call(name, &args)
        .unwrap_or_else(|e| panic!("{name}: {e:?}"))
        .unwrap_or_else(|| panic!("{name}: 非触发器域"))
        .value
}

fn trig(host: &mut TriggerHost) -> i32 {
    call(host, "CreateTrigger", &[])
}

fn cond(host: &mut TriggerHost, code: i32) -> i32 {
    call(host, "Condition", &[code])
}

/// 宿主层 fire（叶值读数供给）：返回分发结果与叶调用轨迹。
fn fire_host(host: &mut TriggerHost, t: i32, leaves: &[(u32, i32)]) -> (DispatchOutcome, Vec<u32>) {
    let mut realm = host.realm(t);
    realm.leaf_readings = Some(LeafReadings::new(leaves));
    let out = dispatch_in(&mut realm, KEY_TIMER_EVENT, true, EvalInput::Real);
    let trace = realm
        .leaf_readings
        .take()
        .map(|r| r.trace)
        .unwrap_or_default();
    (out, trace)
}

fn eval_bool(host: &mut TriggerHost, t: i32) -> Result<bool, String> {
    host.call("TriggerEvaluate", &[slot(t)])
        .map(|s| s.map_or(false, |s| s.value != 0))
        .map_err(|e| e.what.to_string())
}

fn real(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

/// C1 对象模型（经五原生）：子式槽可空、tcnd 包装恒建且不可再入式、入表序。
#[test]
fn c1_host_object_model() {
    let mut host = TriggerHost::new();
    let t = trig(&mut host);
    let (c1, c2) = (cond(&mut host, 0x11), cond(&mut host, 0x12));
    assert_eq!(
        host.boolexpr_node(c1),
        Some(ExprNode::Filter { code: 0x11 })
    );
    assert_eq!(
        host.boolexpr_node(c2),
        Some(ExprNode::Filter { code: 0x12 })
    );
    // 既有树读面保持（E-0211 增补M 向量不动）。
    assert_eq!(host.boolexpr(c1), Some(&BoolExpr::Leaf(0x11)));
    let and = call(&mut host, "And", &[c1, c2]);
    let or = call(&mut host, "Or", &[c1, c2]);
    let not = call(&mut host, "Not", &[and]);
    assert_eq!(
        host.boolexpr_node(and),
        Some(ExprNode::And {
            left: c1,
            right: c2
        })
    );
    assert_eq!(
        host.boolexpr_node(or),
        Some(ExprNode::Or {
            left: c1,
            right: c2
        })
    );
    assert_eq!(host.boolexpr_node(not), Some(ExprNode::Not { child: and }));
    assert!(host.is_boolexpr(c1) && host.is_boolexpr(and) && host.is_boolexpr(not));

    // 非 bExp 族实参→置空（setter is-a 门）：null／触发器句柄／tcnd 包装／野句柄。
    let w = call(&mut host, "TriggerAddCondition", &[t, c1]);
    assert!(!host.is_boolexpr(w), "tcnd 包装不在 bExp 族内");
    for bad in [0, t, w, 0x1234] {
        let h = call(&mut host, "Or", &[bad, c2]);
        assert_eq!(
            host.boolexpr_node(h),
            Some(ExprNode::Or {
                left: bx::NIL,
                right: c2
            }),
            "非 bExp 实参 {bad:#x} 置空"
        );
        let h = call(&mut host, "And", &[c1, bad]);
        assert_eq!(
            host.boolexpr_node(h),
            Some(ExprNode::And {
                left: c1,
                right: bx::NIL
            }),
            "非 bExp 实参 {bad:#x} 置空"
        );
        let h = call(&mut host, "Not", &[bad]);
        assert_eq!(
            host.boolexpr_node(h),
            Some(ExprNode::Not { child: bx::NIL }),
            "非 bExp 实参 {bad:#x} 置空"
        );
    }

    // TriggerAddCondition 恒建 tcnd 包装（c 为 null／非 bExp 族亦然），内层按
    // is-a 门置空；包装不可再入式（勘误 15：boolexpr 读面不再解引包装）。
    let w_null = call(&mut host, "TriggerAddCondition", &[t, 0]);
    let w_wrap = call(&mut host, "TriggerAddCondition", &[t, w]);
    assert!(matches!(host.object(w_null), Some(TrigObj::Wrapper(x)) if *x == bx::NIL));
    assert!(matches!(host.object(w_wrap), Some(TrigObj::Wrapper(x)) if *x == bx::NIL));
    assert_ne!(w_null, 0);
    assert_ne!(w_wrap, 0);
    assert_eq!(host.boolexpr(w), None, "包装不属 boolexpr 读面");
    call(&mut host, "TriggerAddCondition", &[t, or]);
    // 入表序＝AddCondition 调用序（折算环遍历＝入表序，Z3／E4b）。
    let realm = host.realm(t);
    assert_eq!(realm.cond_inner(0), Some(c1));
    assert_eq!(realm.cond_inner(1), Some(bx::NIL));
    assert_eq!(realm.cond_inner(2), Some(bx::NIL));
    assert_eq!(realm.cond_inner(3), Some(or));
    assert_eq!(realm.cond_inner(4), None);
    drop(realm);
    // 既有包装／条件表读面保持。
    assert_eq!(host.object(w), Some(&TrigObj::Wrapper(c1)));
    match host.object(t) {
        Some(TrigObj::Trigger { conditions, .. }) => {
            assert_eq!(conditions, &vec![c1, bx::NIL, bx::NIL, or]);
        }
        other => panic!("trigger 对象形态：{other:?}"),
    }
}

/// C2／U1：宿主层（无 VM 在场）带叶条件＝结构化停（不猜值）；无叶树精确
/// 求值；空码叶＝计 0 非停（增补Z-2 U2 定谳＋C9——2026-12-06 改锚，依据
/// Z-2§1 F2：引擎调码体见内层码空直返 1 不写出参＝无 VM 调用、叶值残留面，
/// 产品偏差①计 0；旧锚「`Condition(null)` 不选边＝结构化停」作废）。
#[test]
fn c2_host_level_leaf_is_structured_stop() {
    let mut host = TriggerHost::new();
    let t = trig(&mut host);
    let c = cond(&mut host, 0x11);
    call(&mut host, "TriggerAddCondition", &[t, c]);
    let err = eval_bool(&mut host, t).unwrap_err();
    assert!(err.contains("boolexpr"), "{err}");
    assert_eq!(
        eval_anchor(&mut host, t),
        bx::va::FN_FILTER_EVAL,
        "拒锚＝CFilterFunc::eval 体"
    );
    // U2 定谳（改锚）：`Condition(null)` 建非空叶（F1.null——解析核无零特判），
    // 叶求值＝InnerCodeEmpty 计 0（偏差①）——AND 折算单条件假、非结构化停。
    let t_null = trig(&mut host);
    let c_null = cond(&mut host, 0);
    call(&mut host, "TriggerAddCondition", &[t_null, c_null]);
    assert_eq!(
        eval_bool(&mut host, t_null),
        Ok(false),
        "空码叶计 0（偏差①）——非停（C9）"
    );

    // 无叶树：TriggerEvaluate 精确求值且不增计数。
    let t2 = trig(&mut host);
    let or_0 = call(&mut host, "Or", &[0, 0]);
    let not_0 = call(&mut host, "Not", &[0]);
    call(&mut host, "TriggerAddCondition", &[t2, or_0]);
    call(&mut host, "TriggerAddCondition", &[t2, not_0]);
    assert_eq!(
        eval_bool(&mut host, t2),
        Ok(false),
        "Or(空,空)／Not(空)＝假"
    );
    let realm = host.realm(t2);
    assert_eq!(realm.eval_count_058(), 0, "TriggerEvaluate 不增计数");
    assert_eq!(realm.exec_count_05c(), 0);
    assert_eq!(realm.last_result_074(), 0, "聚合器全路径写回 last=raw");
    drop(realm);
    // 空条件表＝AND 折算＝真（建模锚，E-0269 §4／C8）。
    let t3 = trig(&mut host);
    assert_eq!(eval_bool(&mut host, t3), Ok(true));
    // And(空,空) 置于 OR 表内：包装在档但内层空→按假。
    let t4 = trig(&mut host);
    call(&mut host, "TriggerAddCondition", &[t4, or_0]);
    call(&mut host, "TriggerAddCondition", &[t4, 0]);
    assert_eq!(eval_bool(&mut host, t4), Ok(false));
}

fn eval_anchor(host: &mut TriggerHost, t: i32) -> u32 {
    match host.call("TriggerEvaluate", &[slot(t)]) {
        Err(e) => e.anchor,
        Ok(_) => panic!("带叶条件须结构化停"),
    }
}

/// C6：TriggerExecute 增两计数、不评条件（叶不被调用＝宿主层无 VM 亦不拒）；
/// TriggerEvaluate 不增计数。
#[test]
fn c6_host_evaluate_execute_counts() {
    let mut host = TriggerHost::new();
    let t = trig(&mut host);
    let c = cond(&mut host, 0x11);
    call(&mut host, "TriggerAddCondition", &[t, c]);
    call(&mut host, "TriggerAddAction", &[t, 0x99]);
    host.realm(t).set_last_result_074(0xBAD);
    call(&mut host, "TriggerExecute", &[t]);
    assert_eq!(host.take_pending_action_entries(), vec![0x99]);
    let realm = host.realm(t);
    assert_eq!(realm.eval_count_058(), 1);
    assert_eq!(realm.exec_count_05c(), 1);
    assert_eq!(
        realm.last_result_074(),
        0xBAD,
        "TriggerExecute 不评条件——[+0x74] 不动"
    );
    drop(realm);
    // TriggerExecuteWait 同体（wait 位不建模——既有注记）。
    call(&mut host, "TriggerExecuteWait", &[t]);
    let realm = host.realm(t);
    assert_eq!((realm.eval_count_058(), realm.exec_count_05c()), (2, 2));
}

const PLAYER_BASE: i32 = 0x3000_0000;
const U_ID: i32 = 0x6866_6f6f; // 'hfoo'

fn group_count(core: &TickExecCore, g: i32) -> i32 {
    core.trigger_journal()
        .iter()
        .rev()
        .find_map(|e| match &e.op {
            TriggerJournalOp::GroupEnumCollected { group, count, .. } if *group == g => {
                Some(*count)
            }
            _ => None,
        })
        .expect("GroupEnumCollected 落档")
}

fn enum_args(g: i32, filter: i32) -> Vec<Slot> {
    vec![slot(g), real(0.0), real(0.0), real(500.0), slot(filter)]
}

/// `GroupEnumUnitsInRangeOfLoc(group, loc, radius, filter)` 实参。
fn enum_loc_args(g: i32, loc: i32, filter: i32) -> Vec<Slot> {
    vec![slot(g), slot(loc), real(500.0), slot(filter)]
}

/// C7：`Filter(code)` 同建叶；native 臂内枚举过滤——不可达 filter＝置空全收；
/// 无叶复合式精确求值；含叶＝同步嵌套 VM 调用（U1）＝结构化拒（锚＝各原生体）。
#[test]
fn c7_filter_in_arm_enum() {
    let mut domain = TickExecDomain::new();
    let core = &mut domain.core;
    let mk_unit = |core: &mut TickExecCore, x: f32| {
        core.try_call(
            "CreateUnit",
            &[
                slot(PLAYER_BASE),
                slot(U_ID),
                Slot {
                    kind: slot_kind::REAL,
                    value: x.to_bits() as i32,
                },
                Slot {
                    kind: slot_kind::REAL,
                    value: 0.0f32.to_bits() as i32,
                },
                Slot {
                    kind: slot_kind::REAL,
                    value: 0.0f32.to_bits() as i32,
                },
            ],
        )
        .expect("CreateUnit 有臂")
        .value
    };
    let g = core
        .try_call("CreateGroup", &[])
        .expect("CreateGroup")
        .value;
    let loc = core
        .try_call("Location", &[real(0.0), real(0.0)])
        .expect("Location")
        .value;
    let _u0 = mk_unit(core, 0.0);
    let _u1 = mk_unit(core, 100.0);
    // 不可达 filter＝置空（FUN_6f222c60 is-a 'bExp' 门）＝全收。
    core.try_call("GroupEnumUnitsInRange", &enum_args(g, 0x1234))
        .expect("不可达 filter 不拒");
    assert_eq!(group_count(core, g), 2);
    core.try_call("GroupEnumUnitsInRangeOfLoc", &enum_loc_args(g, loc, 0x1234))
        .expect("不可达 filter 不拒");
    assert_eq!(group_count(core, g), 2);
    core.try_call(
        "GroupEnumUnitsOfPlayer",
        &[slot(g), slot(PLAYER_BASE), slot(0x1234)],
    )
    .expect("不可达 filter 不拒");
    assert_eq!(group_count(core, g), 2);
    let f = core
        .try_call("CreateForce", &[])
        .expect("CreateForce")
        .value;
    core.try_call("ForceEnumPlayers", &[slot(f), slot(0x1234)])
        .expect("不可达 filter 不拒");

    // 无叶复合式＝精确求值假→空组／空掩码。
    let and0 = core
        .try_call("And", &[slot(0), slot(0)])
        .expect("And")
        .value;
    assert_eq!(
        core.host.boolexpr_node(and0),
        Some(ExprNode::And {
            left: bx::NIL,
            right: bx::NIL
        })
    );
    core.try_call("GroupEnumUnitsInRange", &enum_args(g, and0))
        .expect("无叶树不拒");
    assert_eq!(group_count(core, g), 0);

    // 叶过滤式：`Filter(code)` 同建 CFilterFunc 叶（Z5：与 Condition 同一调用序列）。
    let filter = core
        .try_call(
            "Filter",
            &[Slot {
                kind: slot_kind::CODE,
                value: 0x77,
            }],
        )
        .expect("Filter")
        .value;
    assert_eq!(
        core.host.boolexpr_node(filter),
        Some(ExprNode::Filter { code: 0x77 })
    );
    assert!(core.host.is_boolexpr(filter));
    assert_eq!(
        core.host.boolexpr(filter),
        Some(&BoolExpr::Leaf(0x77)),
        "Filter 与 Condition 同建叶"
    );
    // 含叶＝native 臂内同步嵌套 VM 调用（U1）＝结构化拒；拒锚＝各原生体地址。
    let natives = native_bodies(static_text());
    // InRangeOfLoc 原生体出处＝natives 注册表摘要（E-0253；增补Z 静态摘要 §5 未列）。
    let of_loc = native_table_body(natives_text(), "GroupEnumUnitsInRangeOfLoc");
    let composed = core
        .try_call("Or", &[slot(and0), slot(filter)])
        .expect("Or")
        .value;
    for (name, args, anchor) in [
        (
            "GroupEnumUnitsInRange",
            enum_args(g, filter),
            natives["GroupEnumUnitsInRange"],
        ),
        (
            "GroupEnumUnitsInRange",
            enum_args(g, composed),
            natives["GroupEnumUnitsInRange"],
        ),
        (
            "GroupEnumUnitsInRangeOfLoc",
            enum_loc_args(g, loc, filter),
            of_loc,
        ),
        (
            "GroupEnumUnitsOfPlayer",
            vec![slot(g), slot(PLAYER_BASE), slot(filter)],
            natives["GroupEnumUnitsOfPlayer"],
        ),
        (
            "ForceEnumPlayers",
            vec![slot(f), slot(filter)],
            natives["ForceEnumPlayers"],
        ),
    ] {
        let err = core
            .try_call(name, &args)
            .err()
            .unwrap_or_else(|| panic!("{name}: 叶过滤式须结构化拒"));
        assert_eq!(err.name, name);
        assert_eq!(err.anchor, anchor, "{name} 拒锚");
        assert!(err.what.contains("boolexpr"), "{name}: {}", err.what);
    }
}

/// C8：kind 源＝类型级单点——新触发器 fire 门初值取自源；折算 kind 只能经源
/// 变更（无逐触发器 setter）；fire 门逐触发器值另由 IntMini#2 统计值承载。
#[test]
fn c8_kind_source_type_level() {
    let mut host = TriggerHost::new();
    assert_eq!(host.kind_source(), TriggerKindSource::MODEL_ANCHOR);
    assert_eq!(host.kind_source().fold_kind, 2, "零条件＝AND 折算＝真");
    // 取值＝E10 标定向量「表项 0/1＝2/2」（建模锚只约束 ≠0；实值运行期未取）。
    assert_eq!(
        TriggerKindSource::MODEL_ANCHOR.gate_initial,
        2,
        "fire 门初值＝E10 首向量表项 1"
    );
    let t = trig(&mut host);
    let gate_initial = host.kind_source().gate_initial;
    assert_eq!(host.realm(t).gate_kind_064(), gate_initial);
    // 已建触发器不受源变更影响（初值取自建时源）。
    host.set_kind_source(TriggerKindSource {
        fold_kind: 0,
        gate_initial: 0,
    });
    assert_eq!(host.realm(t).gate_kind_064(), 2);
    let t0 = trig(&mut host);
    let out = dispatch_host(&mut host, t0, KEY_TIMER_EVENT, true, EvalInput::Real);
    assert!(matches!(
        out,
        DispatchOutcome::Fired(report) if report.eval_count_058 == 1
            && !report.kind_gate_open
            && !report.evaluated
            && !report.eval_passed
            && report.exec_count_05c == 0
            && report.actions_queued == 0
    ));
    // fire 门逐触发器写面（IntMini#2 统计值＝E-0327 Enable/DisableTrigger 域；
    // 非 kind 输入面）。
    host.set_gate_stat_064(t, 0);
    let out = dispatch_host(&mut host, t, KEY_TIMER_EVENT, true, EvalInput::Real);
    assert!(matches!(out, DispatchOutcome::Fired(r) if !r.kind_gate_open && r.eval_count_058 == 1));
    // 读数通道同门：门关时 result 不成为评估结果（evaluated／eval_passed 皆假、
    // 计数 ++ 先行）——两通道同一报告形。
    let out = dispatch_host(
        &mut host,
        t0,
        KEY_TIMER_EVENT,
        true,
        EvalInput::Reading {
            gate_kind: 0,
            result: true,
        },
    );
    assert!(
        matches!(
            &out,
            DispatchOutcome::Fired(r)
                if r.eval_count_058 == 2 && !r.kind_gate_open && !r.evaluated
                    && !r.eval_passed && r.exec_count_05c == 0 && r.actions_queued == 0
        ),
        "{out:?}"
    );
}

/// §E9 fire 七 kind × 七步经产品分发站（HostRealm 叶读数供给）。
#[test]
fn e9_fire_through_product_dispatch() {
    for row in e9_fire(emu_text()) {
        let mut host = TriggerHost::new();
        // 配方 `trigger(kind, gate=1)`：fire 门取任意非零值，折算 kind＝向量 kind。
        host.set_kind_source(TriggerKindSource {
            fold_kind: row.kind,
            gate_initial: 1,
        });
        let t = trig(&mut host);
        let c = cond(&mut host, 0x21);
        call(&mut host, "TriggerAddCondition", &[t, c]);
        call(&mut host, "TriggerAddAction", &[t, 0x99]);
        let mut actions = String::new();
        let mut trace = Vec::new();
        for &val in &row.seq {
            let (out, seen) = fire_host(&mut host, t, &[(0x21, val)]);
            let DispatchOutcome::Fired(report) = out else {
                panic!("{out:?}")
            };
            assert!(report.kind_gate_open && report.evaluated);
            actions.push(if report.eval_passed { '1' } else { '0' });
            assert_eq!(report.actions_queued, usize::from(report.eval_passed));
            trace.extend(seen);
        }
        assert_eq!(actions, row.actions, "fire kind={}", row.kind);
        assert_eq!(trace, vec![0x21; 7], "每次都评条件 kind={}", row.kind);
        let realm = host.realm(t);
        assert_eq!(realm.eval_count_058() as i32, row.eval_count);
        assert_eq!(realm.exec_count_05c() as i32, row.exec_count);
    }
}
