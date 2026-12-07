//! E-0211 增补Z 消费验收：boolexpr 对象模型／求值体／折算环／聚合器／入口
//! 衔接／枚举过滤／kind 来源（落码契约 C1–C8）。
//!
//! 证据面：
//! - `docs/evidence/e0211.md` 增补Z（Z1–Z9、C1–C8、验收向量表、勘误候选 13–17）；
//! - 预期值＝`evidence/summaries/e0211-boolexpr-emu.txt` §E1–§E10 行机械解析
//!   （探针 `evidence/parsers/probe_e0211_boolexpr_emu.py` 真字节 uc_emu32）；
//! - 锚地址＝`evidence/summaries/e0211-boolexpr-static.txt` §3/§5/§7/§8 行机械解析。
//!
//! 对拍面：EAX／调用序／事件序／字段终态。三层：
//! 1. 纯核（`war3::world_runtime::boolexpr`，arena realm——本文件）跑全量引擎向量；
//! 2. 产品触发器域（`TriggerHost`+`trigger_events`——`product.rs`）跑同批向量
//!    与 C1/C6/C7/C8 契约；
//! 3. 域层（VM 外 fire）JASS 条件函数真求值 e2e（`domain.rs`）；
//! 4. native 臂内同步嵌套 VM 调用（桥边界续体通道——`machine.rs` 纯核求值机
//!    对拍、`nested.rs` 产品 e2e；E-0211 增补Z 未接项 U1／U4／U5 闭合，
//!    2026-12-05 BOOLEXPR-2）：臂内 `TriggerEvaluate`／枚举过滤式逐候选／物品·
//!    可破坏物回调／臂内 fire 两站同步调码，`TriggerExecute` 动作的槽 2 窗口。
//!
//! 增补Z-2 消费（2026-12-06 BOOLEXPR-3）：条件表活走查（`walk.rs`——删自身/
//! 整表清终止）、臂内 fire 槽面（`ctxslot.rs`——槽 3 三态/槽 6 分量窗）、比较
//! 包装钉值（`cmpint.rs`——CMP_INT 早退/INT2F 位型）。U2 定谳改锚：空码叶＝
//! `InnerCodeEmpty` 计 0、非结构化停（旧注「不选边＝停」作废）；无 VM 在场的
//! 直调桥对含叶式仍为结构化拒（`filter_stations.rs`）。
//!
//! 增补Z-2 C11 消费（2026-12-06 BOOLEXPR-4）：走查形（`walkform.rs`——ForForce
//! 活掩码位 F5.forforce／组走查快照＋活门 F5.snap·livegate／力核活下标 0..11＋
//! cap 活读 F5.force·cap＋逐迭代活读过滤指针 F5.livefilter／门序 F5.fe1..3）。
//!
//! 增补Z-3 消费（2026-12-07 BOOLEXPR-W6）：调码壳全形（`shell.rs`——op 预算
//! 0x493e0/超时叶=0 出参零写 H1.oplimit/布尔位型透传 G1.ret_arm/出口站恰 6 无
//! 0 号站 G1.exits）、0x12 通知 VM-attended 边界（`shell.rs`——通知后泵挂起请
//! 求同步跑完/未变化零通知 G2.post_skip/0x11 写先于名查 G2.c11_order）、槽8
//! 带写契约（`slot8.rs`——seq 基恒 0 H2.zero/双站记录 H2.station1·slot8/
//! REQAPP·REQFLUSH 字节布局 G3）、kind 来源勘误注记（`shell.rs` C16——无类型
//! 级缓存 H3.qcache）。

#![allow(dead_code)]

mod common;
// 测试 crate 根的子模块目录＝根文件所在目录（`tests/`），子模块文件放同名子目录须显式 path。
#[path = "battle_boolexpr_e0211/cmpint.rs"]
mod cmpint;
#[path = "battle_boolexpr_e0211/ctxslot.rs"]
mod ctxslot;
#[path = "battle_boolexpr_e0211/domain.rs"]
mod domain;
#[path = "battle_boolexpr_e0211/filter_stations.rs"]
mod filter_stations;
#[path = "battle_boolexpr_e0211/jass.rs"]
mod jass;
#[path = "battle_boolexpr_e0211/machine.rs"]
mod machine;
#[path = "battle_boolexpr_e0211/nested.rs"]
mod nested;
#[path = "battle_boolexpr_e0211/product.rs"]
mod product;
#[path = "battle_boolexpr_e0211/shell.rs"]
mod shell;
#[path = "battle_boolexpr_e0211/slot8.rs"]
mod slot8;
#[path = "battle_boolexpr_e0211/vec.rs"]
mod vec;
#[path = "battle_boolexpr_e0211/walk.rs"]
mod walk;
#[path = "battle_boolexpr_e0211/walkform.rs"]
mod walkform;

use std::collections::{BTreeMap, VecDeque};
use std::path::Path;

use common::sha256;
use vec::{
    body_addr, e1, e10, e2, e3, e4, e5, e6, e6_stale, e7, e7_input, e8, e9_bodies, e9_fire,
    eval_bodies, native_bodies, native_table_body, parse_expr, section, slots, Cond, E7Input,
    GroupStepTok, Spec,
};
use war3::world_runtime::boolexpr::{
    self as bx, ExprNode, GroupGate, GroupStep, LeafOutcome, TriggerKindSource,
};

const STATIC_SUMMARY: &str = "evidence/summaries/e0211-boolexpr-static.txt";
const EMU_SUMMARY: &str = "evidence/summaries/e0211-boolexpr-emu.txt";
/// 两摘要 LF 归一 sha256（BOOLEXPR-EV R97 登记值）。
const STATIC_SHA256_LF: &str = "5279db70dbe4a196a9554e35330fa4a6bf5c536ded842810735e8d7f08efdd27";
const EMU_SHA256_LF: &str = "b211ba2dcb94d975b417c6af7b3a8b289a16415feaa17164600c8d826d35f66f";
const GAME_DLL: &str = "testdata/WarcraftIIIFrozenThrone/Game.dll";
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
/// natives 注册表摘要（E-0253／E-0211 原生面：`序号 site name fn sig` 行）。
const NATIVES_SUMMARY: &str = "evidence/summaries/e0211-natives.txt";

fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_evidence(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_lf(bytes: &[u8]) -> String {
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    hex(&sha256(&lf))
}

fn emu_text() -> &'static str {
    static TEXT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    TEXT.get_or_init(|| String::from_utf8(read_evidence(EMU_SUMMARY)).unwrap())
}

fn static_text() -> &'static str {
    static TEXT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    TEXT.get_or_init(|| String::from_utf8(read_evidence(STATIC_SUMMARY)).unwrap())
}

fn natives_text() -> &'static str {
    static TEXT: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    TEXT.get_or_init(|| String::from_utf8(read_evidence(NATIVES_SUMMARY)).unwrap())
}

/// 调用序列的期望串（`-`＝空）。
fn calls(s: &str) -> String {
    if s == "-" {
        String::new()
    } else {
        s.to_string()
    }
}

fn join(seq: &[String]) -> String {
    seq.concat()
}

// ===== 证据钉值与锚地址 =====

#[test]
fn evidence_pins_and_anchor_addresses() {
    assert_eq!(sha256_lf(&read_evidence(STATIC_SUMMARY)), STATIC_SHA256_LF);
    assert_eq!(sha256_lf(&read_evidence(EMU_SUMMARY)), EMU_SHA256_LF);
    let dll = repo_root().join(GAME_DLL);
    if dll.exists() {
        assert_eq!(hex(&sha256(&std::fs::read(&dll).unwrap())), GAME_DLL_SHA256);
    }
    let st = static_text();
    // 两摘要首段目标哈希与测试钉值同源。
    assert!(st.contains(GAME_DLL_SHA256), "静态摘要目标哈希");
    assert!(emu_text().contains(GAME_DLL_SHA256), "emu 摘要目标哈希");

    // §3 六求值体（vt+0x78 槽 30）。
    let bodies = eval_bodies(st);
    assert_eq!(bodies["CBooleanExpr"], bx::va::FN_EVAL_BASE_EXPR);
    assert_eq!(bodies["CFilterFunc"], bx::va::FN_FILTER_EVAL);
    assert_eq!(bodies["CBooleanBinaryOp"], bx::va::FN_EVAL_BASE_BINOP);
    assert_eq!(bodies["CBooleanAnd"], bx::va::FN_EVAL_AND);
    assert_eq!(bodies["CBooleanOr"], bx::va::FN_EVAL_OR);
    assert_eq!(bodies["CBooleanNot"], bx::va::FN_EVAL_NOT);

    // §5 原生体地址（native 臂结构化拒锚；与 S7 方法体分列——原生体尾跳方法体）。
    let natives = native_bodies(st);
    assert_eq!(
        natives["TriggerEvaluate"],
        bx::va::FN_NATIVE_TRIGGER_EVALUATE
    );
    assert_eq!(natives["TriggerExecute"], bx::va::FN_NATIVE_TRIGGER_EXECUTE);
    assert_eq!(
        natives["TriggerAddCondition"],
        bx::va::FN_NATIVE_TRIGGER_ADD_CONDITION
    );
    assert_eq!(
        natives["GroupEnumUnitsInRange"],
        bx::va::FN_NATIVE_GROUP_ENUM_IN_RANGE
    );
    assert_eq!(
        natives["GroupEnumUnitsOfPlayer"],
        bx::va::FN_NATIVE_GROUP_ENUM_OF_PLAYER
    );
    assert_eq!(
        natives["ForceEnumPlayers"],
        bx::va::FN_NATIVE_FORCE_ENUM_PLAYERS
    );
    // InRangeOfLoc 原生体不在增补Z 静态摘要 §5——出处 E-0253（natives 注册表主块行）。
    assert_eq!(
        native_table_body(natives_text(), "GroupEnumUnitsInRangeOfLoc"),
        bx::va::FN_NATIVE_GROUP_ENUM_IN_RANGE_OF_LOC
    );
    assert_eq!(
        native_table_body(natives_text(), "GroupEnumUnitsInRange"),
        bx::va::FN_NATIVE_GROUP_ENUM_IN_RANGE,
        "两摘同名同址"
    );

    // §6/§7/§8b/§11 事件路径体。
    assert_eq!(body_addr(st, "折算环 FUN_"), bx::va::FN_EVAL_LOOP);
    assert_eq!(body_addr(st, "聚合器 FUN_"), bx::va::FN_EVAL_AGGREGATOR);
    assert_eq!(body_addr(st, "S7.jumptable"), bx::va::FN_AGG_JUMP_TABLE);
    assert_eq!(body_addr(st, "S7.evaluate"), bx::va::FN_TRIGGER_EVALUATE);
    assert_eq!(body_addr(st, "S7.execute "), bx::va::FN_TRIGGER_EXECUTE);
    assert_eq!(body_addr(st, "S7.fire "), bx::va::FN_FIRE);
    assert_eq!(body_addr(st, "S8b.groupcb"), bx::va::FN_GROUP_CALLBACK);
    assert_eq!(body_addr(st, "S8b.enumsetup "), bx::va::FN_GROUP_ENUM_SETUP);
    assert_eq!(body_addr(st, "S8b.forceenum"), bx::va::FN_FORCE_ENUM_BODY);
    assert_eq!(
        body_addr(st, "CAgentPtr 取整 FUN_"),
        bx::va::FN_INTMINI_READ
    );
    assert_eq!(body_addr(st, "S11.trig9"), bx::va::FN_TRIGGER_SLOT9_ATTACH);
    assert_eq!(
        body_addr(st, "code 持有者, a1..a5) ret 0x14"),
        bx::va::FN_CALL_CODE
    );

    // §8 取值原生→槽号（C7 压槽号）。
    let slot_of = slots(st);
    assert_eq!(slot_of["GetFilterUnit"], bx::slot::FILTER_UNIT);
    assert_eq!(slot_of["GetFilterPlayer"], bx::slot::FILTER_PLAYER);
    assert_eq!(
        slot_of["GetFilterDestructable"],
        bx::slot::FILTER_DESTRUCTABLE
    );
    assert_eq!(slot_of["GetFilterItem"], bx::slot::FILTER_ITEM);
    assert_eq!(slot_of["GetEnumUnit"], bx::slot::ENUM_UNIT);
    assert_eq!(slot_of["GetEnumPlayer"], bx::slot::ENUM_PLAYER);
    assert_eq!(slot_of["GetEnumDestructable"], bx::slot::ENUM_DESTRUCTABLE);
    assert_eq!(slot_of["GetEnumItem"], bx::slot::ENUM_ITEM);
    assert_eq!(
        slot_of["GetTriggeringTrigger"],
        bx::slot::TRIGGERING_TRIGGER
    );
    // 摘要文本值（防解析错位）。
    assert_eq!(slot_of["GetFilterUnit"], 7);
    assert_eq!(slot_of["GetFilterPlayer"], 8);
    assert_eq!(slot_of["GetFilterDestructable"], 9);
    assert_eq!(slot_of["GetFilterItem"], 14);
    assert_eq!(slot_of["GetTriggeringTrigger"], 2);
}

// ===== arena realm（引擎对象域的测试替身——纯核对拍面） =====

#[derive(Default)]
struct Arena {
    nodes: Vec<ExprNode>,
    leaf_handles: BTreeMap<String, i32>,
    names: BTreeMap<u32, String>,
    vals: BTreeMap<u32, i32>,
    /// 叶求值供给：None＝`Ran{状态码 1, 出参=vals}`；Some＝逐次出队。
    outcomes: Option<VecDeque<Result<LeafOutcome, bx::EvalBlocked>>>,
    trace: Vec<String>,
    // 触发器 this 域（条件链自 +0x38 起沿 +4 的元素序；计数/last/kind 单元）。
    conds: Vec<Option<i32>>,
    eval_count: u32,
    exec_count: u32,
    last: i32,
    fold_kind: i32,
    gate: i32,
}

impl Arena {
    fn add(&mut self, node: ExprNode) -> i32 {
        self.nodes.push(node);
        self.nodes.len() as i32
    }

    fn leaf(&mut self, name: &str) -> i32 {
        if let Some(&h) = self.leaf_handles.get(name) {
            return h;
        }
        let code = self.names.len() as u32 + 1;
        self.names.insert(code, name.to_string());
        let h = self.add(ExprNode::Filter { code });
        self.leaf_handles.insert(name.to_string(), h);
        h
    }

    fn build(&mut self, spec: &Spec) -> i32 {
        match spec {
            Spec::Empty => bx::NIL,
            Spec::BaseExpr | Spec::BaseBop => self.add(ExprNode::Base),
            Spec::Leaf(name) => self.leaf(name),
            Spec::And(a, b) => {
                let left = self.build(a);
                let right = self.build(b);
                self.add(ExprNode::And { left, right })
            }
            Spec::Or(a, b) => {
                let left = self.build(a);
                let right = self.build(b);
                self.add(ExprNode::Or { left, right })
            }
            Spec::Not(a) => {
                let child = self.build(a);
                self.add(ExprNode::Not { child })
            }
        }
    }

    fn build_conds(&mut self, conds: &[Cond]) {
        self.conds = conds
            .iter()
            .map(|c| match c {
                Cond::Expr(spec) => Some(self.build(spec)),
                // 无包装（节点 +8 空）与空子式（包装 +0x24 空）在折算环同为
                // 「计 0 不调」（Z3）——arena 以 `Some(NIL)` 承载；`None` 只表链尾。
                Cond::NoWrapper | Cond::NullExpr => Some(bx::NIL),
            })
            .collect();
    }

    fn set_vals(&mut self, pairs: &[(&str, i32)]) {
        for (name, v) in pairs {
            let h = self.leaf_handles[*name];
            let ExprNode::Filter { code } = self.nodes[h as usize - 1] else {
                panic!("{name} 非叶");
            };
            self.vals.insert(code, *v);
        }
    }

    /// 叶句柄→叶名（`NIL`＝空；摘要 E8「字段」列同文）。
    fn name_of(&self, handle: i32) -> String {
        match self.node(handle) {
            None => "空".to_string(),
            Some(ExprNode::Filter { code }) => self.names[&code].clone(),
            Some(_) => panic!("{handle:#x} 非叶"),
        }
    }

    /// 触发器计数/last/kind 单元复位（条件表不动）。
    fn trig(&mut self, fold_kind: i32, gate: i32) {
        self.eval_count = 0;
        self.exec_count = 0;
        self.last = 0;
        self.fold_kind = fold_kind;
        self.gate = gate;
    }

    /// 句柄→节点（`NIL`＝空；trait 方法 [`bx::ExprRealm::boolexpr_node`] 的固有形；
    /// 池外句柄＝None——非 boolexpr 族对象不在本 arena 建模）。
    fn node(&self, handle: i32) -> Option<ExprNode> {
        if handle == bx::NIL {
            None
        } else {
            self.nodes.get(handle as usize - 1).copied()
        }
    }
}

impl bx::ExprRealm for Arena {
    fn boolexpr_node(&self, handle: i32) -> Option<ExprNode> {
        self.node(handle)
    }

    fn eval_leaf(&mut self, code: u32) -> Result<LeafOutcome, bx::EvalBlocked> {
        self.trace.push(self.names[&code].clone());
        match &mut self.outcomes {
            Some(queue) => queue.pop_front().expect("叶求值供给队列已空"),
            None => Ok(LeafOutcome::Ran {
                status: 1,
                out: self.vals.get(&code).copied().unwrap_or(0),
            }),
        }
    }
}

impl bx::TriggerRealm for Arena {
    fn eval_count_058(&self) -> u32 {
        self.eval_count
    }

    fn set_eval_count_058(&mut self, v: u32) {
        self.eval_count = v;
    }

    fn exec_count_05c(&self) -> u32 {
        self.exec_count
    }

    fn set_exec_count_05c(&mut self, v: u32) {
        self.exec_count = v;
    }

    fn last_result_074(&self) -> i32 {
        self.last
    }

    fn set_last_result_074(&mut self, v: i32) {
        self.last = v;
    }

    fn fold_kind(&self) -> i32 {
        self.fold_kind
    }

    fn gate_kind_064(&self) -> i32 {
        self.gate
    }

    fn cond_inner(&self, index: usize) -> Option<i32> {
        self.conds.get(index).copied().flatten()
    }
}

// ===== §E1 And／Or／Not × {空, 叶0, 叶1} =====

#[test]
fn e1_and_or_not_table_and_truthy() {
    let (table, truthy) = e1(emu_text());
    assert_eq!(table.len(), 21, "E1 表 21 式");
    assert_eq!(truthy.len(), 6, "E1 真值归一 6 式");
    for row in &table {
        let mut a = Arena::default();
        a.leaf("T");
        a.leaf("F");
        a.set_vals(&[("T", 1), ("F", 0)]);
        let h = a.build(&row.spec);
        let got = bx::eval_expr(&mut a, h).expect("E1 式无阻断");
        assert_eq!(row.got, row.want, "摘要自洽 {:?}", row.spec);
        assert_eq!(got, row.want, "EAX {:?}", row.spec);
        assert_eq!(
            join(&a.trace),
            calls(&row.want_calls),
            "调用序 {:?}",
            row.spec
        );
    }
    for row in &truthy {
        let mut a = Arena::default();
        for name in ["T", "N7", "NF"] {
            a.leaf(name);
        }
        a.set_vals(&[("T", 1), ("N7", 7), ("NF", -1)]);
        let h = a.build(&row.spec);
        let got = bx::eval_expr(&mut a, h).expect("E1 真值式无阻断");
        assert_eq!(row.got, row.want, "摘要自洽");
        assert_eq!(got, row.want, "真值归一 {:?}", row.spec);
        assert_eq!(
            join(&a.trace),
            calls(&row.want_calls),
            "调用序 {:?}",
            row.spec
        );
    }
}

// ===== §E2 两层嵌套五式 × 全部叶赋值 =====

fn leaf_names(spec: &Spec) -> Vec<String> {
    fn walk(spec: &Spec, out: &mut Vec<String>) {
        match spec {
            Spec::Leaf(name) => out.push(name.clone()),
            Spec::And(a, b) | Spec::Or(a, b) => {
                walk(a, out);
                walk(b, out);
            }
            Spec::Not(a) => walk(a, out),
            Spec::Empty | Spec::BaseExpr | Spec::BaseBop => {}
        }
    }
    let mut out = Vec::new();
    walk(spec, &mut out);
    out
}

#[test]
fn e2_two_level_nesting_all_assignments() {
    let rows = e2(emu_text());
    assert_eq!(rows.len(), 80, "五式 × 全部叶赋值");
    let mut titles: Vec<&str> = rows.iter().map(|r| r.title.as_str()).collect();
    titles.dedup();
    assert_eq!(titles.len(), 5, "两层嵌套五式");
    for row in &rows {
        let mut a = Arena::default();
        let names = leaf_names(&row.spec);
        let h = a.build(&row.spec);
        for (name, bit) in names.iter().zip(&row.assignment) {
            a.set_vals(&[(name.as_str(), *bit as i32)]);
        }
        let got = bx::eval_expr(&mut a, h).expect("E2 式无阻断");
        assert_eq!(row.got, row.want, "摘要自洽");
        assert_eq!(got, row.want, "EAX {} 赋值 {}", row.title, join(&names));
        assert_eq!(
            join(&a.trace),
            calls(&row.calls),
            "调用序 {} {:?}",
            row.title,
            row.assignment
        );
    }
}

// ===== §E3 基类求值体 =====

#[test]
fn e3_base_class_bodies() {
    let rows = e3(emu_text());
    assert_eq!(rows.len(), 6);
    for row in &rows {
        let mut a = Arena::default();
        a.leaf("T");
        a.leaf("F");
        a.set_vals(&[("T", 1), ("F", 0)]);
        let h = a.build(&row.spec);
        let got = bx::eval_expr(&mut a, h).expect("E3 式无阻断");
        assert_eq!(
            got, row.want,
            "{:?}（期望 {} 实得 {}）",
            row.spec, row.want, row.got
        );
        assert_eq!(join(&a.trace), calls(&row.calls), "调用序 {:?}", row.spec);
    }
    // 两基类体直调恒 1（`mov eax,1; ret`）。
    let mut a = Arena::default();
    for spec in [Spec::BaseExpr, Spec::BaseBop] {
        let h = a.build(&spec);
        assert_eq!(bx::eval_expr(&mut a, h), Ok(1));
    }
    assert!(a.trace.is_empty());
}

// ===== §E4 折算环 =====

#[test]
fn e4_fold_loop_72() {
    let rows = e4(emu_text());
    assert_eq!(rows.len(), 72, "kind 0–7 × 九表");
    for row in &rows {
        let mut a = Arena::default();
        a.leaf("T");
        a.leaf("F");
        a.set_vals(&[("T", 1), ("F", 0)]);
        a.build_conds(&row.conds);
        a.trig(row.kind, 1);
        let got = i32::from(bx::fold(&mut a).expect("E4 无阻断"));
        assert_eq!(row.got, row.want, "摘要自洽");
        assert_eq!(
            got,
            row.want,
            "折算 kind={} 条件数 {}",
            row.kind,
            row.conds.len()
        );
        assert_eq!(
            join(&a.trace),
            calls(&row.calls),
            "调用序 kind={}",
            row.kind
        );
    }
}

/// §E4b：真字节建链三次后折算环调用序 A,B,C,D＝入表序（先加先评）。
#[test]
fn e4b_add_condition_chain_order() {
    let e4b = section(emu_text(), "§E4b ");
    let pass = e4b
        .iter()
        .find(|l| l.contains("E4b.chain"))
        .expect("E4b.chain 行");
    assert!(pass.contains("调用序 A,B,C,D＝入表序"), "{pass}");
    let mut a = Arena::default();
    for name in ["A", "B", "C", "D"] {
        a.leaf(name);
    }
    // 探针赋值 A,B,C,D＝1,0,0,1。
    a.set_vals(&[("A", 1), ("B", 0), ("C", 0), ("D", 1)]);
    let ab = a.build(&parse_expr("And(A,B)"));
    let c = a.build(&parse_expr("C"));
    let not_d = a.build(&parse_expr("Not(D)"));
    a.conds = vec![Some(ab), Some(c), Some(not_d)];
    for kind in [0, 2] {
        a.trig(kind, 1);
        let base = a.trace.len();
        assert_eq!(bx::fold(&mut a), Ok(false), "kind={kind}");
        assert_eq!(join(&a.trace[base..]), "ABCD", "入表序 kind={kind}");
    }
}

// ===== §E5 聚合器 =====

#[test]
fn e5_aggregator_table_64() {
    let rows = e5(emu_text());
    assert_eq!(rows.len(), 64, "kind 0–7 × first × last × raw");
    for row in &rows {
        let agg = bx::aggregate_table(row.kind, row.first, row.last, row.raw);
        assert_eq!(
            (row.got_eax, row.got_last),
            (row.want_eax, row.want_last),
            "摘要自洽"
        );
        assert_eq!(
            (agg.eax, agg.last),
            (row.want_eax, row.want_last),
            "kind={} first={} last={} raw={}",
            row.kind,
            row.first,
            row.last,
            row.raw
        );
        // 经 realm 全链（单叶条件表给出 raw；first=计数==1；last=进入时值）。
        let mut a = Arena::default();
        let r = a.leaf("R");
        a.set_vals(&[("R", row.raw)]);
        a.conds = vec![Some(r)];
        a.trig(row.kind, 1);
        a.eval_count = u32::from(row.first);
        a.last = row.last;
        let eax = bx::aggregate(&mut a).expect("E5 无阻断");
        assert_eq!(
            (eax, a.last),
            (row.want_eax, row.want_last),
            "全链 kind={} first={} last={} raw={}",
            row.kind,
            row.first,
            row.last,
            row.raw
        );
    }
}

// ===== §E6 CFilterFunc::eval 门序与透传 =====

#[test]
fn e6_filter_leaf_gates_and_passthrough() {
    let rows = e6(emu_text());
    assert_eq!(rows.len(), 12, "CFilterFunc::eval 十二向量");
    for row in &rows {
        // 门序五路（code 引用空／句柄不解析／'+agl' 不符／休眠）＝不可达→真且
        // 不调 VM；其余＝VM 已调（状态码／出参取自标题）。
        let outcome = match row.title.strip_prefix("VM 返 ") {
            // 行形二种：`S、出参 N`／`S（出参位置写 1）`——状态码取首段数字。
            Some(rest) => {
                let status: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
                let out = if rest.contains("出参位置写 1") {
                    1
                } else {
                    rest.split("出参 ")
                        .nth(1)
                        .unwrap()
                        .split('、')
                        .next()
                        .unwrap()
                        .parse()
                        .unwrap()
                };
                LeafOutcome::Ran {
                    status: status.parse().unwrap(),
                    out,
                }
            }
            None => LeafOutcome::Unreachable,
        };
        assert_eq!(
            u32::from(matches!(outcome, LeafOutcome::Ran { .. })),
            row.vm_calls,
            "VM 调用次数 {}",
            row.title
        );
        assert_eq!(row.got, row.want, "摘要自洽");
        assert_eq!(bx::leaf_value(&outcome), row.want, "EAX {}", row.title);
    }
    // E6.stale：内层码空＝原版读未初始化出参（残留值不入契约）——产品**有意
    // 偏差**计 0（C2 注记要求）。
    assert_ne!(e6_stale(emu_text()), 0, "残留值非零才构成偏差注记");
    assert_eq!(bx::leaf_value(&LeafOutcome::InnerCodeEmpty), 0);
}

// ===== §E7 组枚举逐单位回调 =====

#[test]
fn e7_group_callback_gate_order_16() {
    let rows = e7(emu_text());
    assert_eq!(rows.len(), 16);
    for row in &rows {
        let (input, filter): (E7Input, Option<Spec>) = e7_input(&row.title);
        let mut a = Arena::default();
        a.leaf("T");
        a.leaf("F");
        a.set_vals(&[("T", 1), ("F", 0)]);
        let filter = filter.map(|spec| a.build(&spec)).unwrap_or(bx::NIL);
        let gate = GroupGate {
            limit: input.limit,
            count: input.count,
            owner: input.owner,
            unit_type: input.unit_type_gate,
        };
        let want_steps: Vec<GroupStep> = row
            .events
            .iter()
            .map(|tok| match tok {
                GroupStepTok::Ref(k) => GroupStep::UnitRef(*k),
                GroupStepTok::Type(k) => GroupStep::UnitType(*k),
                GroupStepTok::Push => GroupStep::PushFilterUnit,
                GroupStepTok::Add => GroupStep::GroupAdd,
                GroupStepTok::Pop => GroupStep::PopFilterUnit,
                GroupStepTok::Dtor => GroupStep::ReleaseRef,
            })
            .collect();
        let out = bx::group_callback(
            &mut a,
            &gate,
            input.unit_ok,
            0, // 单位属主号（探针 e7：单位恒 owner=0）
            input.unit_type,
            input.refcnt,
            filter,
            input.add_rc,
        )
        .expect("E7 无阻断");
        assert_eq!(
            (row.got, row.got_count),
            (row.want, row.want_count),
            "摘要自洽"
        );
        assert_eq!(
            (out.eax, out.count),
            (row.want, row.want_count),
            "{}",
            row.title
        );
        assert_eq!(out.steps, want_steps, "事件序 {}", row.title);
        assert_eq!(join(&a.trace), calls(&row.calls), "叶调用序 {}", row.title);
    }
}

// ===== §E8 setter is-a 门七步 =====

#[test]
fn e8_setter_is_a_gate_seven_steps() {
    let steps = e8(emu_text());
    assert_eq!(steps.len(), 7);
    let mut a = Arena::default();
    let (t, f, old) = (a.leaf("T"), a.leaf("F"), a.leaf("OLD"));
    // tcnd 包装句柄——非 bExp 族（arena 无此节点＝`boolexpr_node` 返 None）。
    const WRAPPER: i32 = 0x7f00_0001;
    let arg = |s: &str| match s {
        "T" => t,
        "F" => f,
        "OLD" => old,
        "W" => WRAPPER,
        "0" => bx::NIL,
        other => panic!("E8 实参 {other}"),
    };
    let mut rc: BTreeMap<i32, i32> = BTreeMap::from([(t, 5), (f, 5), (old, 1)]);
    let mut objs: BTreeMap<&str, [i32; 2]> = BTreeMap::from([
        ("Or", [bx::NIL, bx::NIL]),
        ("And(OLD)", [old, bx::NIL]),
        ("And2", [bx::NIL, bx::NIL]),
    ]);
    for step in &steps {
        let mut fields = objs[step.target];
        let (na, nb) = bx::setter_args(&a, arg(step.a), arg(step.b));
        let mut dtors: Vec<String> = Vec::new();
        // 探针 `model_setter` 转录（引用计数换手＝引擎内存管理面，产品以所有权
        // 代之不建模；此处只验 is-a 门归一后的字段终态）。
        for (i, new) in [na, nb].into_iter().enumerate() {
            if fields[i] != new {
                if fields[i] != bx::NIL {
                    let c = rc.get_mut(&fields[i]).unwrap();
                    *c -= 1;
                    if *c == 0 {
                        dtors.push(a.name_of(fields[i]));
                    }
                }
                if new != bx::NIL {
                    *rc.entry(new).or_insert(0) += 1;
                }
                fields[i] = new;
            }
        }
        objs.insert(step.target, fields);
        let got: Vec<String> = fields.iter().map(|h| a.name_of(*h)).collect();
        assert_eq!(got, step.fields, "{} 字段", step.title);
        assert_eq!(
            [rc[&t], rc[&f], rc[&old]],
            step.rc,
            "{} 引用计数",
            step.title
        );
        assert_eq!(dtors, step.dtors, "{} 本步析构", step.title);
    }
}

// ===== §E9 TriggerEvaluate／TriggerExecute／fire =====

#[test]
fn e9_evaluate_execute_fire_bodies() {
    let bodies = e9_bodies(emu_text());
    let mut a = Arena::default();
    let t = a.leaf("T");
    a.set_vals(&[("T", 1)]);
    a.conds = vec![Some(t)];
    // TriggerEvaluate：压槽 2→聚合器→弹槽 2；[0x58]/[0x5c] 不变、[0x74] 写回。
    a.trig(0, 1);
    a.eval_count = 7;
    let eax = bx::evaluate(&mut a).expect("E9 无阻断");
    assert_eq!(
        (eax, [a.eval_count as i32, a.exec_count as i32, a.last]),
        (bodies.evaluate.0, bodies.evaluate.1),
        "TriggerEvaluate"
    );
    // TriggerExecute：压槽 2→[0x58]++→[0x5c]++→动作环；条件叶不被调用。
    a.trace.clear();
    a.last = 0xBAD;
    bx::execute(&mut a);
    assert!(a.trace.is_empty(), "TriggerExecute 不评条件");
    assert_eq!(
        [a.eval_count as i32, a.exec_count as i32, a.last],
        bodies.execute,
        "TriggerExecute"
    );
    // fire 门 kind=0：[0x58]++ 后即返。
    a.trig(0, 0);
    a.trace.clear();
    let out = bx::fire(&mut a).expect("E9 无阻断");
    assert_eq!((out.gate_open, out.run), (false, false));
    assert_eq!(a.eval_count as i32, bodies.fire_gate0_eval);
    assert_eq!(a.exec_count, 0);
    assert!(a.trace.is_empty());
}

#[test]
fn e9_fire_seven_kinds_sequence() {
    let rows = e9_fire(emu_text());
    assert_eq!(rows.len(), 7);
    for row in &rows {
        let mut a = Arena::default();
        let t = a.leaf("T");
        a.conds = vec![Some(t)];
        a.trig(row.kind, 1);
        let mut actions = String::new();
        for &val in &row.seq {
            a.set_vals(&[("T", val)]);
            let out = bx::fire(&mut a).expect("E9 无阻断");
            actions.push(if out.run { '1' } else { '0' });
        }
        assert_eq!(
            actions, row.actions,
            "fire kind={}（条件序 {:?}）",
            row.kind, row.seq
        );
        assert_eq!(
            a.eval_count as i32, row.eval_count,
            "[0x58] kind={}",
            row.kind
        );
        assert_eq!(
            a.exec_count as i32, row.exec_count,
            "[0x5c] kind={}",
            row.kind
        );
        assert_eq!(join(&a.trace), "TTTTTTT", "每次都评条件 kind={}", row.kind);
    }
}

// ===== §E10 挂接链（P④ 写方）→ C8 kind 源 =====

#[test]
fn e10_attach_kind_source() {
    let rows = e10(emu_text());
    assert_eq!(rows.len(), 4, "已挂接四行（对照行不入契约）");
    for row in &rows {
        // C8：两枚 kind 取自域对象 q 表项 0／1——产品=类型级 kind 源。
        let source = TriggerKindSource {
            fold_kind: row.kind0,
            gate_initial: row.kind1,
        };
        let mut a = Arena::default();
        let t = a.leaf("T");
        a.conds = vec![Some(t)];
        let mut fold = [0, 0];
        for (i, val) in [1, 0].into_iter().enumerate() {
            a.set_vals(&[("T", val)]);
            a.trig(source.fold_kind, source.gate_initial);
            fold[i] = i32::from(bx::fold(&mut a).expect("E10 无阻断"));
        }
        assert_eq!(
            (fold[0], fold[1]),
            row.fold,
            "折算[T=1]/[T=0] 表项 {}/{}",
            row.kind0,
            row.kind1
        );
        a.set_vals(&[("T", 1)]);
        a.trig(source.fold_kind, source.gate_initial);
        a.eval_count = row.eval_count as u32;
        assert_eq!(
            bx::fire(&mut a).expect("E10 无阻断").run,
            row.enters,
            "fire(T=1) 表项 {}/{}",
            row.kind0,
            row.kind1
        );
    }
}
