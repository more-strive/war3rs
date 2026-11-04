//! startloc 域测试：定义/绑定/prio 表读写回 + Convert memo 惯用法

use crate::{Interp, Value};

const NATIVES: &str = "
native ConvertStartLocPrio takes integer i returns startlocprio
native DefineStartLocation takes integer whichStartLoc, real x, real y returns nothing
native SetPlayerStartLocation takes player whichPlayer, integer whichStartLoc returns nothing
native SetStartLocPrioCount takes integer whichStartLoc, integer prioSlotCount returns nothing
native SetStartLocPrio takes integer whichStartLoc, integer prioSlotIndex, integer otherStartLocIndex, startlocprio priority returns nothing
native GetStartLocPrioSlot takes integer whichStartLoc, integer prioSlotIndex returns integer
native GetStartLocPrio takes integer whichStartLoc, integer prioSlotIndex returns startlocprio
native GetStartLocationX takes integer whichStartLocation returns real
native GetStartLocationY takes integer whichStartLocation returns real
native Player takes integer i returns player
";

fn load(src: &str) -> Interp<'static> {
    let prog = w3jass::parse(&format!("{NATIVES}\n{src}")).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    it.call("main").expect("main");
    it
}

fn real(it: &Interp<'_>, n: &str) -> f32 {
    match it.global(n) {
        Some(Value::Real(v)) => *v,
        o => panic!("{n} 应为实数，实际 {o:?}"),
    }
}

fn int(it: &Interp<'_>, n: &str) -> i32 {
    match it.global(n) {
        Some(Value::Int(v)) => *v,
        o => panic!("{n} 应为整数，实际 {o:?}"),
    }
}

fn flag(it: &Interp<'_>, n: &str) -> bool {
    match it.global(n) {
        Some(Value::Bool(b)) => *b,
        o => panic!("{n} 应为布尔，实际 {o:?}"),
    }
}

/// config 期惯用法全链：定义 → 绑定 → prio 铺表 → 读回（真常量 ==）
#[test]
fn define_bind_prio_roundtrip() {
    let it = load(
        "
globals
startlocprio PRIO_HIGH = ConvertStartLocPrio(1)
startlocprio PRIO_LOW = ConvertStartLocPrio(0)
real x0 = -1.0
real y3 = -1.0
integer slot0 = -1
integer slot1 = -1
boolean prio_ok = false
boolean memo_same = false
endglobals
function main takes nothing returns nothing
    call DefineStartLocation(0, 100.0, 200.0)
    call DefineStartLocation(3, 400.0, 800.0)
    call SetPlayerStartLocation(Player(2), 3)
    call SetStartLocPrioCount(0, 1)
    call SetStartLocPrio(0, 0, 3, PRIO_HIGH)
    call SetStartLocPrio(0, 1, 5, PRIO_LOW)
    set x0 = GetStartLocationX(0)
    set y3 = GetStartLocationY(3)
    set slot0 = GetStartLocPrioSlot(0, 0)
    set slot1 = GetStartLocPrioSlot(0, 1)
    set prio_ok = GetStartLocPrio(0, 0) == PRIO_HIGH
    set memo_same = ConvertStartLocPrio(1) == PRIO_HIGH
endfunction",
    );
    assert_eq!(real(&it, "x0"), 100.0, "X 读回");
    assert_eq!(real(&it, "y3"), 800.0, "索引 3 读回（稀疏定义）");
    assert_eq!(int(&it, "slot0"), 3, "prio 槽 0 指向 loc 3");
    assert_eq!(int(&it, "slot1"), 5, "prio 槽 1 指向 loc 5");
    assert!(flag(&it, "prio_ok"), "GetStartLocPrio 回常量本体（memo）");
    assert!(flag(&it, "memo_same"), "Convert 族同码同柄");
}

/// 越界/未设防御：未定义索引答 0，未写 prio 槽答 0/LOW 柄
#[test]
fn undefined_indices_answer_zero() {
    let it = load(
        "
globals
real x_bad = -1.0
integer slot_bad = -1
boolean prio_bad_low = false
endglobals
function main takes nothing returns nothing
    set x_bad = GetStartLocationX(7)
    set slot_bad = GetStartLocPrioSlot(7, 0)
    set prio_bad_low = GetStartLocPrio(7, 0) == ConvertStartLocPrio(0)
endfunction",
    );
    assert_eq!(real(&it, "x_bad"), 0.0, "未定义索引如实 0");
    assert_eq!(int(&it, "slot_bad"), 0);
    assert!(flag(&it, "prio_bad_low"), "未设槽答 LOW 常量柄");
}
