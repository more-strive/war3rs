//! 条件表活走查（E-0211 增补Z-2 C10／Z-2§2 F3 消费，2026-12-06）：折算环＝活
//! 走查非快照——臂内头插即入走查、删未访即跳（其后顺延）、**删自身／整表清即
//! 终止**（引擎=包装节点三清沿 +4 读空；结果＝已走部分的累计）。产品承载＝
//! `TriggerHost` 条件表删除事件日志（`CondRemoval`）＋`fold`／
//! `TriggerEvalMachine` 终止判定。
//!
//! 向量面：F3.add／F3.rem／F3.remself／F3.clear／F3.stable（引擎真字节）。向
//! 量之外的「删自身有后继」变体＝**契约文本推导、非向量**（F3.remself 的表无
//! 后继；引擎侧依据＝C10「删自身即沿 +4 读空终止」＋F3.rem 伴生面「节点
//! {+0,+4,+8} 三清」），测试名与断言注明。伴生面（tcnd 包装借出链、节点三清、
//! Storm 释放、包装 vt 槽23 拆接、哨兵双链回写）＝引擎对象内部结构，产品 Vec
//! 无对应对象——消费注记Z-3 登记「无产品对象」，不建占位结构。

use std::collections::BTreeMap;

use war3::script_runtime::stream_vm::Slot;
use war3::script_runtime::trigger_host::TriggerHost;
use war3::world_runtime::boolexpr::{
    self as bx, CondRemoval, EvalBlocked, ExprNode, ExprRealm, LeafOutcome, TriggerRealm,
};

use super::jass;

/// 臂内改表动作（条件函数求值期间的真体调用——产品经宿主同一删除/清空半体，
/// 即 TriggerRemoveCondition／TriggerClearConditions 的删除事件承载）。
#[derive(Debug, Clone, Copy)]
enum ArmOp {
    /// TriggerAddCondition(t, d)——头插（引擎恒建包装挂新端；产品 push 入表序尾）。
    Add(i32),
    /// TriggerRemoveCondition(t, handle)——按首个同内层项删。
    Remove(i32),
    /// TriggerClearConditions(t)。
    Clear,
}

/// 走查测试 realm：叶求值执行脚本化臂内改表并返回定值；表与删除事件经
/// [`TriggerHost`]（与产品同一写入/记录面）。
struct WalkRealm {
    host: TriggerHost,
    trigger: i32,
    /// 叶进入字→返回值（非 0=真）。
    vals: BTreeMap<u32, i32>,
    /// 叶进入字→求值时执行的臂内动作。
    ops: BTreeMap<u32, ArmOp>,
    /// 叶调用轨迹（进入字，调用序）。
    trace: Vec<u32>,
}

fn handle(h: i32) -> Slot {
    Slot {
        kind: war3::jass::slot_kind::HANDLE,
        value: h,
    }
}

fn int(v: i32) -> Slot {
    Slot {
        kind: war3::jass::slot_kind::INTEGER,
        value: v,
    }
}

impl WalkRealm {
    fn new(_seed: i32) -> Self {
        // 触发器经产品原生建（句柄自生成器取——表在真触发器域对象上）。
        let mut host = TriggerHost::new();
        let trigger = host
            .call("CreateTrigger", &[])
            .unwrap_or_else(|e| panic!("CreateTrigger: {e:?}"))
            .expect("CreateTrigger 属触发器域")
            .value;
        WalkRealm {
            host,
            trigger,
            vals: BTreeMap::new(),
            ops: BTreeMap::new(),
            trace: Vec::new(),
        }
    }

    fn call(&mut self, name: &str, args: &[Slot]) -> i32 {
        self.host
            .call(name, args)
            .unwrap_or_else(|e| panic!("{name}: {e:?}"))
            .unwrap_or_else(|| panic!("{name}: 非触发器域"))
            .value
    }

    /// 经 Condition 原生建叶（只建不入表——臂内 Add 动作用）。
    fn create_leaf(&mut self, code: u32) -> i32 {
        self.call("Condition", &[int(code as i32)])
    }

    /// 经 Condition/TriggerAddCondition 原生建叶并入表（产品真路径——恒建
    /// tcnd 包装、`[包装+0x24]`=c）。
    fn add_cond(&mut self, code: u32) -> i32 {
        let leaf = self.create_leaf(code);
        self.call("TriggerAddCondition", &[handle(self.trigger), handle(leaf)]);
        leaf
    }

    fn arm_op(&mut self, _code: u32, op: ArmOp) {
        match op {
            ArmOp::Add(d) => {
                self.call("TriggerAddCondition", &[handle(self.trigger), handle(d)]);
            }
            ArmOp::Remove(h) => {
                assert!(
                    self.host
                        .remove_trigger_condition(self.trigger, h)
                        .is_some(),
                    "臂内删除应在表（产品面协议错）"
                );
            }
            ArmOp::Clear => {
                let cleared = self.host.clear_trigger_conditions(self.trigger);
                assert!(!cleared.is_empty(), "臂内整表清应非空（产品面协议错）");
            }
        }
    }

    fn conditions(&self) -> Vec<i32> {
        match self.host.object(self.trigger) {
            Some(war3::script_runtime::trigger_host::TrigObj::Trigger { conditions, .. }) => {
                conditions.clone()
            }
            _ => Vec::new(),
        }
    }
}

impl ExprRealm for WalkRealm {
    fn boolexpr_node(&self, handle: i32) -> Option<ExprNode> {
        self.host.boolexpr_node(handle)
    }

    fn eval_leaf(&mut self, code: u32) -> Result<LeafOutcome, EvalBlocked> {
        self.trace.push(code);
        if let Some(op) = self.ops.get(&code).copied() {
            self.arm_op(code, op);
        }
        Ok(LeafOutcome::Ran {
            status: 1,
            out: self.vals.get(&code).copied().unwrap_or(0),
        })
    }
}

impl TriggerRealm for WalkRealm {
    fn eval_count_058(&self) -> u32 {
        1
    }
    fn set_eval_count_058(&mut self, _v: u32) {}
    fn exec_count_05c(&self) -> u32 {
        0
    }
    fn set_exec_count_05c(&mut self, _v: u32) {}
    fn last_result_074(&self) -> i32 {
        0
    }
    fn set_last_result_074(&mut self, _v: i32) {}
    fn fold_kind(&self) -> i32 {
        // OR 折算（F3 向量 trig(0) 同形——跨条件无短路的对照面）。
        0
    }
    fn gate_kind_064(&self) -> i32 {
        2
    }
    fn cond_inner(&self, index: usize) -> Option<i32> {
        self.conditions().get(index).copied()
    }
    fn take_cond_removals(&mut self) -> Vec<CondRemoval> {
        self.host.take_trigger_cond_removals(self.trigger)
    }
}

/// 建表（入表序逐项 Condition(code)+TriggerAddCondition）。
fn table(realm: &mut WalkRealm, codes: &[u32]) {
    for &code in codes {
        realm.add_cond(code);
    }
}

/// F3.add：叶 a 臂内头插 d ⇒ 走查序 a,b,c,d（新条件即入走查；OR 折全真=1）。
#[test]
fn f3_add_head_insert_enters_walk() {
    let mut realm = WalkRealm::new(0x10);
    table(&mut realm, &[0xa1, 0xb1, 0xc1]);
    let d = realm.create_leaf(0xd1);
    realm.ops.insert(0xa1, ArmOp::Add(d));
    for v in [0xa1u32, 0xb1, 0xc1, 0xd1] {
        realm.vals.insert(v, 1);
    }
    let got = bx::fold(&mut realm).expect("无叶即无结构化停");
    assert_eq!(realm.trace, vec![0xa1, 0xb1, 0xc1, 0xd1], "F3.add 走查序");
    assert!(got, "OR 折全真＝1");
}

/// F3.rem：叶 b 臂内删未访 c ⇒ 走查 a,b 即止、c 零调（其后若有条件则顺延——
/// Vec 活读下标序即入表序）。
#[test]
fn f3_rem_unvisited_skipped() {
    let mut realm = WalkRealm::new(0x10);
    table(&mut realm, &[0xa2, 0xb2, 0xc2]);
    let c = realm.conditions()[2];
    realm.ops.insert(0xb2, ArmOp::Remove(c));
    for v in [0xa2u32, 0xb2, 0xc2] {
        realm.vals.insert(v, 1);
    }
    let got = bx::fold(&mut realm).expect("无叶即无结构化停");
    assert_eq!(realm.trace, vec![0xa2, 0xb2], "F3.rem：c 零调");
    assert!(got);
}

/// F3.remself（向量）：叶 b 删自身（表 [a,b] 无后继）⇒ 走查 a,b 后终止；
/// 被删条件自身的值计入已走累计（引擎环序 eval→折→沿 +4 前进）。
#[test]
fn f3_remself_terminates() {
    let mut realm = WalkRealm::new(0x10);
    table(&mut realm, &[0xa3, 0xb3]);
    let b = realm.conditions()[1];
    realm.ops.insert(0xb3, ArmOp::Remove(b));
    // OR 折、a=0/b=1：若 b 的值未计入累计，OR 折将为假——钉「折算先于终止」。
    realm.vals.insert(0xa3, 0);
    realm.vals.insert(0xb3, 1);
    let got = bx::fold(&mut realm).expect("无叶即无结构化停");
    assert_eq!(realm.trace, vec![0xa3, 0xb3], "F3.remself 走查序");
    assert!(got, "删自身叶的值计入已走累计（OR 折 1）");
    assert!(
        realm
            .host
            .take_trigger_cond_removals(realm.trigger)
            .is_empty(),
        "删除事件已被走查方取走（零残留）"
    );
}

/// 删自身**有后继**变体（契约文本推导、非向量——F3.remself 表无后继）：表
/// [a,b,c]、叶 b 删自身 ⇒ 引擎节点三清沿 +4 读空 ⇒ 走查终止、c 不调（非「跳过
/// b 续走 c」）。依据＝C10「删自身即沿 +4 读空终止」＋F3.rem 伴生面「节点
/// {+0,+4,+8} 三清」。
#[test]
fn remself_with_successor_terminates_derived_not_vector() {
    let mut realm = WalkRealm::new(0x10);
    table(&mut realm, &[0xa4, 0xb4, 0xc4]);
    let b = realm.conditions()[1];
    realm.ops.insert(0xb4, ArmOp::Remove(b));
    for v in [0xa4u32, 0xb4, 0xc4] {
        realm.vals.insert(v, 1);
    }
    let got = bx::fold(&mut realm).expect("无叶即无结构化停");
    assert_eq!(
        realm.trace,
        vec![0xa4, 0xb4],
        "删自身有后继：走查终止、c 零调（契约文本推导、非向量）"
    );
    assert!(got);
}

/// F3.clear：叶 a 臂内整表清 ⇒ 只走 a（b 零调）；andMode 折空表＝剩余累计
/// （引擎向量：a=1 ⇒ 折 1）。
#[test]
fn f3_clear_terminates_with_partial_acc() {
    let mut realm = WalkRealm::new(0x10);
    table(&mut realm, &[0xa5, 0xb5]);
    realm.ops.insert(0xa5, ArmOp::Clear);
    realm.vals.insert(0xa5, 1);
    realm.vals.insert(0xb5, 1);
    let got = bx::fold(&mut realm).expect("无叶即无结构化停");
    assert_eq!(realm.trace, vec![0xa5], "F3.clear：b 零调");
    assert!(got, "andMode 折空表＝剩余累计 1");
}

/// F3.stable 对照：无臂内改表 ⇒ 旧→新全走无短路（OR 折 x1=0,x2=1 → 1）。
#[test]
fn f3_stable_walks_all() {
    let mut realm = WalkRealm::new(0x10);
    table(&mut realm, &[0x1, 0x2]);
    realm.vals.insert(0x1, 0);
    realm.vals.insert(0x2, 1);
    let got = bx::fold(&mut realm).expect("无叶即无结构化停");
    assert_eq!(realm.trace, vec![0x1, 0x2], "F3.stable：全走无短路");
    assert!(got);
}

/// 续体机同判（`TriggerEvalMachine` Evaluate 形——臂内 TriggerEvaluate 与宿主层
/// fold 同一终止语义）：删自身有后继变体在机上同形终止。
#[test]
fn machine_remself_terminates_same_as_fold() {
    use war3::world_runtime::boolexpr::{EvalKind, Step};
    let mut realm = WalkRealm::new(0x10);
    table(&mut realm, &[0xa6, 0xb6, 0xc6]);
    let b = realm.conditions()[1];
    realm.ops.insert(0xb6, ArmOp::Remove(b));
    for v in [0xa6u32, 0xb6, 0xc6] {
        realm.vals.insert(v, 1);
    }
    let mut machine = bx::TriggerEvalMachine::new(EvalKind::Evaluate);
    let done = loop {
        match machine
            .step(&mut realm)
            .expect("无叶挂起（WalkRealm 即时叶）")
        {
            Step::Done(out) => break out,
            Step::Suspended => panic!("WalkRealm 叶即时取值＝不挂起（产品面协议错）"),
        }
    };
    let bx::EvalOutcome::Eax(eax) = done else {
        panic!("Evaluate 机结局恒为 Eax");
    };
    assert_eq!(realm.trace, vec![0xa6, 0xb6], "机侧删自身终止、c 零调");
    assert_eq!(eax, 1, "已走累计（a=1,b=1）经七路表真值出口");
}

// ===== 域层 e2e：臂内 fire 走查中的删自身（真 JASS 条件函数经续体通道）=====

const SRC_WALK: &str = "type trigger extends handle
type triggercondition extends handle
type player extends handle
globals
    trigger gt = null
    triggercondition tc_b = null
    integer seq = 0
endglobals
function ca takes nothing returns boolean
    set seq = seq * 10 + 1
    return true
endfunction
function cb_delself takes nothing returns boolean
    set seq = seq * 10 + 2
    call TriggerRemoveCondition(gt, tc_b)
    return true
endfunction
function cc takes nothing returns boolean
    set seq = seq * 10 + 3
    return true
endfunction
function act_a takes nothing returns nothing
    set seq = seq * 10 + 1
endfunction
function setup takes nothing returns nothing
    set gt = CreateTrigger()
    call TriggerAddCondition(gt, Condition(function ca))
    set tc_b = TriggerAddCondition(gt, Condition(function cb_delself))
    call TriggerAddCondition(gt, Condition(function cc))
    call TriggerRegisterPlayerEvent(gt, Player(1), 13)
    call TriggerAddAction(gt, function act_a)
endfunction
function fire_defeat takes nothing returns nothing
    call RemovePlayer(Player(1), 1)
endfunction
function read_seq takes nothing returns integer
    return seq
endfunction
";

/// 臂内 fire（RemovePlayer）目标条件表走查中的删自身：走查 b 时条件函数真体
/// TriggerRemoveCondition(gt, tc_b) 删自身 ⇒ 点火体（`TriggerEvalMachine` 经
/// `ArmRealm::take_cond_removals`）终止、cc 不调；已走累计真 ⇒ 动作仍执行
/// （引擎=节点三清沿 +4 读空终止，C10——有后继变体为契约文本推导面）。
#[test]
fn in_arm_fire_remself_terminates_walk() {
    let out = jass::compile(SRC_WALK);
    let asm = jass::assemble(&out);
    let program = asm.program();
    let mut domain = jass::boot_domain(&program);
    jass::run_fn(&mut domain, &program, "setup");
    domain.core.map_host_mut().slot_states.insert(1, 1);

    jass::run_fn(&mut domain, &program, "fire_defeat");
    // 序：ca 条件(1)→cb 条件+删自身(2)→cc 零调→动作 ca(1)→native 后续无。
    assert_eq!(
        jass::read_int(&mut domain, &program, "read_seq"),
        121,
        "走查 a,b 终止（c 零调）＋动作环执行一次"
    );
}
