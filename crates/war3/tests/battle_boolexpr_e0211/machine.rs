//! 续体形求值机对拍（E-0211 增补Z U1／U4 消费的纯核侧）。
//!
//! `ExprMachine`≡`bx::eval_expr`、`TriggerEvalMachine`≡`bx::evaluate`／`bx::fire`：
//! 引擎向量（E1／E2／E4／E5／E9）＋随机树——EAX、叶调用序、触发器字段终态逐项相等；
//! 逐叶挂起→回填→续跑（每一叶处挂起各跑一遍＋全程逐叶挂起）。
#![allow(dead_code)]

use super::vec::{e1, e2, e4, e5, e9_fire, Cond, Spec};
use super::{emu_text, leaf_names, Arena};
use war3::world_runtime::boolexpr::{
    self as bx, EvalKind, EvalOutcome, ExprMachine, ExprNode, ExprRealm, LeafOutcome, Step,
    TriggerEvalMachine,
};

/// 挂起策略：第 n 次叶请求处挂起／每一次叶请求都挂起。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Policy {
    At(usize),
    All,
}

/// 挂起策略 realm：命中策略处不取值、登记请求并挂起；其余即时委派 arena。
struct Suspend<'a> {
    arena: &'a mut Arena,
    policy: Policy,
    calls: usize,
    pending: Option<u32>,
}

impl bx::ExprRealm for Suspend<'_> {
    fn boolexpr_node(&self, handle: i32) -> Option<ExprNode> {
        self.arena.boolexpr_node(handle)
    }

    fn eval_leaf(&mut self, code: u32) -> Result<LeafOutcome, bx::EvalBlocked> {
        self.arena.eval_leaf(code)
    }

    fn leaf_request(&mut self, code: u32) -> Result<Option<LeafOutcome>, bx::EvalBlocked> {
        let n = self.calls;
        self.calls += 1;
        if self.policy == Policy::All || self.policy == Policy::At(n) {
            assert!(self.pending.is_none(), "上一请求未回填又挂起");
            self.pending = Some(code);
            Ok(None)
        } else {
            self.arena.eval_leaf(code).map(Some)
        }
    }
}

impl bx::TriggerRealm for Suspend<'_> {
    fn eval_count_058(&self) -> u32 {
        self.arena.eval_count_058()
    }
    fn set_eval_count_058(&mut self, v: u32) {
        self.arena.set_eval_count_058(v);
    }
    fn exec_count_05c(&self) -> u32 {
        self.arena.exec_count_05c()
    }
    fn set_exec_count_05c(&mut self, v: u32) {
        self.arena.set_exec_count_05c(v);
    }
    fn last_result_074(&self) -> i32 {
        self.arena.last_result_074()
    }
    fn set_last_result_074(&mut self, v: i32) {
        self.arena.set_last_result_074(v);
    }
    fn fold_kind(&self) -> i32 {
        self.arena.fold_kind()
    }
    fn gate_kind_064(&self) -> i32 {
        self.arena.gate_kind_064()
    }
    fn cond_inner(&self, index: usize) -> Option<i32> {
        self.arena.cond_inner(index)
    }
}

/// 直写形：`eval_expr` 的（EAX，叶调用序）。
fn direct_expr(setup: impl FnOnce(&mut Arena) -> i32) -> (i32, Vec<String>) {
    let mut a = Arena::default();
    let root = setup(&mut a);
    let v = bx::eval_expr(&mut a, root).expect("直写形无阻断");
    (v, a.trace.clone())
}

/// 续体形：机器按策略挂起，挂起处由 arena 即时取值模拟「VM 跑完该叶」后回填。
fn machine_expr(setup: impl FnOnce(&mut Arena) -> i32, policy: Policy) -> (i32, Vec<String>) {
    let mut a = Arena::default();
    let root = setup(&mut a);
    let mut s = Suspend {
        arena: &mut a,
        policy,
        calls: 0,
        pending: None,
    };
    let mut m = ExprMachine::new(root);
    // 协议：挂起中只可 `resume`（再 `step`＝协议错）——首步后只经回填续跑。
    let mut cur = m.step(&mut s).expect("续体形无阻断");
    let v = loop {
        match cur {
            Step::Done(v) => break v,
            Step::Suspended => {
                assert!(m.is_suspended());
                assert!(m.step(&mut s).is_err(), "挂起中再 step＝协议错");
                let code = s.pending.take().expect("挂起须留请求");
                let out = s.arena.eval_leaf(code).expect("回填取值无阻断");
                cur = m.resume(&mut s, &out).expect("续跑无阻断");
            }
        }
    };
    assert!(s.pending.is_none(), "完成时无未回填请求");
    (v, s.arena.trace.clone())
}

/// 触发器字段终态（[0x58]／[0x5c]／[0x74]）。
type Fields = (u32, u32, i32);

fn fields(a: &Arena) -> Fields {
    (a.eval_count, a.exec_count, a.last)
}

/// 直写形：`evaluate`／`fire` 的（结局，叶调用序，字段终态）。
fn direct_trig(
    kind: EvalKind,
    setup: impl FnOnce(&mut Arena),
) -> (EvalOutcome, Vec<String>, Fields) {
    let mut a = Arena::default();
    setup(&mut a);
    let out = match kind {
        EvalKind::Evaluate => EvalOutcome::Eax(bx::evaluate(&mut a).expect("直写形无阻断")),
        EvalKind::Fire => EvalOutcome::Fired(bx::fire(&mut a).expect("直写形无阻断")),
    };
    (out, a.trace.clone(), fields(&a))
}

fn machine_trig(
    kind: EvalKind,
    setup: impl FnOnce(&mut Arena),
    policy: Policy,
) -> (EvalOutcome, Vec<String>, Fields) {
    let mut a = Arena::default();
    setup(&mut a);
    let mut s = Suspend {
        arena: &mut a,
        policy,
        calls: 0,
        pending: None,
    };
    let mut m = TriggerEvalMachine::new(kind);
    let mut cur = m.step(&mut s).expect("续体形无阻断");
    let out = loop {
        match cur {
            Step::Done(out) => break out,
            Step::Suspended => {
                assert!(m.step(&mut s).is_err(), "挂起中再 step＝协议错");
                let code = s.pending.take().expect("挂起须留请求");
                let leaf = s.arena.eval_leaf(code).expect("回填取值无阻断");
                cur = m.resume(&mut s, &leaf).expect("续跑无阻断");
            }
        }
    };
    assert!(s.pending.is_none(), "完成时无未回填请求");
    let f = fields(s.arena);
    (out, s.arena.trace.clone(), f)
}

/// 式的叶数（＝可挂起点数上界）。
fn leaf_count(spec: &Spec) -> usize {
    match spec {
        Spec::Leaf(_) => 1,
        Spec::And(a, b) | Spec::Or(a, b) => leaf_count(a) + leaf_count(b),
        Spec::Not(a) => leaf_count(a),
        Spec::Empty | Spec::BaseExpr | Spec::BaseBop => 0,
    }
}

/// 一式对拍：直写形 vs 续体形（即时／第 k 叶挂起∀k／全程逐叶挂起）。
fn check_expr(spec: &Spec, leaves: &[&str], vals: &[(&str, i32)], tag: &str) {
    let want = direct_expr(|a| {
        for name in leaves {
            a.leaf(name);
        }
        a.set_vals(vals);
        a.build(spec)
    });
    let n_calls = want.1.len();
    assert!(
        n_calls <= leaf_count(spec),
        "{tag}：调用序长 {n_calls} 超叶数 {}",
        leaf_count(spec)
    );
    for k in 0..n_calls {
        let got = machine_expr(
            |a| {
                for name in leaves {
                    a.leaf(name);
                }
                a.set_vals(vals);
                a.build(spec)
            },
            Policy::At(k),
        );
        assert_eq!(got, want, "{tag}：第 {k} 叶处挂起续跑");
    }
    let got = machine_expr(
        |a| {
            for name in leaves {
                a.leaf(name);
            }
            a.set_vals(vals);
            a.build(spec)
        },
        Policy::All,
    );
    assert_eq!(got, want, "{tag}：全程逐叶挂起续跑");
}

/// 触发器入口对拍：直写形 vs 续体形（即时／第 k 叶挂起∀k／全程逐叶挂起）。
fn check_trig(kind: EvalKind, setup: impl Fn(&mut Arena) + Copy, tag: &str) {
    let want = direct_trig(kind, setup);
    for k in 0..=want.1.len() {
        let got = machine_trig(kind, setup, Policy::At(k));
        assert_eq!(got, want, "{tag}：第 {k} 叶处挂起续跑");
    }
    let got = machine_trig(kind, setup, Policy::All);
    assert_eq!(got, want, "{tag}：全程逐叶挂起续跑");
}

// ===== 引擎向量 =====

#[test]
fn machine_e1_and_or_not_table_and_truthy() {
    let (table, truthy) = e1(emu_text());
    assert_eq!(table.len(), 21);
    assert_eq!(truthy.len(), 6);
    for row in &table {
        check_expr(&row.spec, &["T", "F"], &[("T", 1), ("F", 0)], "E1 表");
    }
    for row in &truthy {
        check_expr(
            &row.spec,
            &["T", "N7", "NF"],
            &[("T", 1), ("N7", 7), ("NF", -1)],
            "E1 真值归一",
        );
    }
}

#[test]
fn machine_e2_two_level_nesting_all_assignments() {
    let rows = e2(emu_text());
    assert_eq!(rows.len(), 80);
    for row in &rows {
        let names = leaf_names(&row.spec);
        let leaves: Vec<&str> = names.iter().map(String::as_str).collect();
        let vals: Vec<(&str, i32)> = names
            .iter()
            .zip(&row.assignment)
            .map(|(n, v)| (n.as_str(), *v as i32))
            .collect();
        check_expr(&row.spec, &leaves, &vals, "E2");
    }
}

#[test]
fn machine_e4_e5_fold_and_aggregate_through_evaluate() {
    // E4：折算环 kind 0–7 × 九表（经 TriggerEvaluate 入口＝聚合器全链）。
    let rows = e4(emu_text());
    assert_eq!(rows.len(), 72);
    for row in &rows {
        check_trig(
            EvalKind::Evaluate,
            |a| {
                a.leaf("T");
                a.leaf("F");
                a.set_vals(&[("T", 1), ("F", 0)]);
                a.build_conds(&row.conds);
                a.trig(row.kind, 1);
            },
            "E4",
        );
    }
    // E5：聚合器 kind 0–7 × first × last × raw（单叶条件表给出 raw）。
    let rows = e5(emu_text());
    assert_eq!(rows.len(), 64);
    for row in &rows {
        let got = machine_trig(
            EvalKind::Evaluate,
            |a| {
                let r = a.leaf("R");
                a.set_vals(&[("R", row.raw)]);
                a.conds = vec![Some(r)];
                a.trig(row.kind, 1);
                a.eval_count = u32::from(row.first);
                a.last = row.last;
            },
            Policy::All,
        );
        assert_eq!(
            got.0,
            EvalOutcome::Eax(row.want_eax),
            "E5 EAX kind={} first={} last={} raw={}",
            row.kind,
            row.first,
            row.last,
            row.raw
        );
        assert_eq!(
            got.2 .2, row.want_last,
            "E5 新 last kind={} first={} last={} raw={}",
            row.kind, row.first, row.last, row.raw
        );
    }
}

#[test]
fn machine_e9_fire_seven_kinds_sequence() {
    let rows = e9_fire(emu_text());
    assert_eq!(rows.len(), 7);
    for row in &rows {
        for &val in &row.seq {
            check_trig(
                EvalKind::Fire,
                |a| {
                    let t = a.leaf("T");
                    a.set_vals(&[("T", val)]);
                    a.conds = vec![Some(t)];
                    a.trig(row.kind, 1);
                },
                "E9 fire",
            );
        }
        // 七步序列的计数终态（每次 fire 都评条件——与直写形七连发对拍）。
        let want = {
            let mut a = Arena::default();
            let t = a.leaf("T");
            a.conds = vec![Some(t)];
            a.trig(row.kind, 1);
            for &val in &row.seq {
                a.set_vals(&[("T", val)]);
                bx::fire(&mut a).unwrap();
            }
            (a.eval_count as i32, a.exec_count as i32)
        };
        assert_eq!(
            want,
            (row.eval_count, row.exec_count),
            "E9 计数 kind={}",
            row.kind
        );
    }
}

#[test]
fn machine_e9_gate_closed_and_evaluate_leaves_counts() {
    // fire 门 kind=0：[0x58]++ 后即返、不评条件、零叶调用。
    let got = machine_trig(
        EvalKind::Fire,
        |a| {
            let t = a.leaf("T");
            a.set_vals(&[("T", 1)]);
            a.conds = vec![Some(t)];
            a.trig(0, 0);
        },
        Policy::All,
    );
    assert_eq!(
        got.0,
        EvalOutcome::Fired(bx::FireResult {
            gate_open: false,
            run: false
        })
    );
    assert!(got.1.is_empty(), "门关零叶调用");
    assert_eq!(got.2, (1, 0, 0));
    // TriggerEvaluate：不增两计数、[0x74] 写回（E9 体）。
    let got = machine_trig(
        EvalKind::Evaluate,
        |a| {
            let t = a.leaf("T");
            a.set_vals(&[("T", 1)]);
            a.conds = vec![Some(t)];
            a.trig(0, 1);
            a.eval_count = 7;
        },
        Policy::All,
    );
    assert_eq!(got.0, EvalOutcome::Eax(1));
    assert_eq!(got.2, (7, 0, 1), "TriggerEvaluate 不增计数、写回 last");
}

// ===== 随机树（LCG 镜像；定向向量之外的对拍面） =====

struct Lcg(u32);

impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0
    }
    fn below(&mut self, n: u32) -> u32 {
        self.next() % n
    }
}

/// 随机式（深度≤3；叶取 T／F／N7／NF／Z）。
fn random_spec(rng: &mut Lcg, depth: u32) -> Spec {
    let names = ["T", "F", "N7", "NF", "Z"];
    if depth == 0 || rng.below(3) == 0 {
        return Spec::Leaf(names[rng.below(5) as usize].to_string());
    }
    match rng.below(5) {
        0 => Spec::And(
            Box::new(random_spec(rng, depth - 1)),
            Box::new(random_spec(rng, depth - 1)),
        ),
        1 => Spec::Or(
            Box::new(random_spec(rng, depth - 1)),
            Box::new(random_spec(rng, depth - 1)),
        ),
        2 => Spec::Not(Box::new(random_spec(rng, depth - 1))),
        3 => Spec::Empty,
        _ => Spec::BaseExpr,
    }
}

#[test]
fn machine_random_trees_match_eval_expr() {
    let mut rng = Lcg(0xE0211);
    for i in 0..300 {
        let spec = random_spec(&mut rng, 3);
        // 叶值随机（含非 0/1 与负值——真值归一面）。
        let vals: Vec<(&str, i32)> = [("T", 0), ("F", 0), ("N7", 0), ("NF", 0), ("Z", 0)]
            .iter()
            .map(|(n, _)| (*n, (rng.below(4) as i32 - 1) * (1 + rng.below(3) as i32)))
            .collect();
        let tag = format!("随机式 #{i}");
        let want = direct_expr(|a| {
            for (n, _) in &vals {
                a.leaf(n);
            }
            a.set_vals(&vals);
            a.build(&spec)
        });
        let n_calls = want.1.len();
        for k in 0..n_calls {
            let got = machine_expr(
                |a| {
                    for (n, _) in &vals {
                        a.leaf(n);
                    }
                    a.set_vals(&vals);
                    a.build(&spec)
                },
                Policy::At(k),
            );
            assert_eq!(got, want, "{tag}：第 {k} 叶处挂起续跑");
        }
        let got = machine_expr(
            |a| {
                for (n, _) in &vals {
                    a.leaf(n);
                }
                a.set_vals(&vals);
                a.build(&spec)
            },
            Policy::All,
        );
        assert_eq!(got, want, "{tag}：全程逐叶挂起续跑");
    }
}

#[test]
fn machine_random_condition_tables_match_evaluate_and_fire() {
    let mut rng = Lcg(0xB001);
    for i in 0..200 {
        // 条件表 0–5 条：表达式／无包装（计 0 不调）／空子式。
        let n = rng.below(6);
        let mut conds: Vec<Cond> = Vec::new();
        for _ in 0..n {
            match rng.below(4) {
                0 => conds.push(Cond::NoWrapper),
                1 => conds.push(Cond::NullExpr),
                _ => conds.push(Cond::Expr(random_spec(&mut rng, 2))),
            }
        }
        let kind = rng.below(8) as i32;
        let gate = [0, 1, 2][rng.below(3) as usize];
        // 每条随机式用同一叶值域。
        let vals: Vec<(&str, i32)> = [("T", 0), ("F", 0), ("N7", 0), ("NF", 0), ("Z", 0)]
            .iter()
            .map(|(n, _)| (*n, (rng.below(3) as i32 - 1)))
            .collect();
        let eval_count = rng.below(3);
        let last = (rng.below(3) as i32 - 1) as i32;
        let tag = format!("随机条件表 #{i}");
        for &ek in &[EvalKind::Evaluate, EvalKind::Fire] {
            let setup = |a: &mut Arena| {
                for (n, _) in &vals {
                    a.leaf(n);
                }
                a.set_vals(&vals);
                a.build_conds(&conds);
                a.trig(kind, gate);
                a.eval_count = eval_count;
                a.last = last;
            };
            let want = direct_trig(ek, setup);
            for k in 0..=want.1.len() {
                let got = machine_trig(ek, setup, Policy::At(k));
                assert_eq!(got, want, "{tag}：{ek:?} 第 {k} 叶处挂起续跑");
            }
            let got = machine_trig(ek, setup, Policy::All);
            assert_eq!(got, want, "{tag}：{ek:?} 全程逐叶挂起续跑");
        }
    }
}

#[test]
fn machine_resume_without_suspension_is_a_protocol_error() {
    let mut a = Arena::default();
    let t = a.leaf("T");
    a.set_vals(&[("T", 1)]);
    let mut s = Suspend {
        arena: &mut a,
        policy: Policy::At(usize::MAX),
        calls: 0,
        pending: None,
    };
    let mut m = ExprMachine::new(t);
    assert_eq!(m.step(&mut s), Ok(Step::Done(1)), "即时形一步完成");
    let fresh = ExprMachine::new(t);
    let mut fresh = fresh;
    let out = LeafOutcome::Ran { status: 1, out: 1 };
    assert!(fresh.resume(&mut s, &out).is_err(), "未挂起即回填＝协议错");
    let mut tm = TriggerEvalMachine::new(EvalKind::Evaluate);
    assert!(tm.resume(&mut s, &out).is_err(), "触发器机同");
}
