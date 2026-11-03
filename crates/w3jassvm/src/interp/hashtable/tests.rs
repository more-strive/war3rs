//! hashtable 域测试：全型往返 / 单槽型抹除 / 删与 Flush / 句柄键惯用法

use crate::{Interp, Value};

const NATIVES: &str = "
native InitHashtable takes nothing returns hashtable
native SaveInteger takes hashtable table, integer parentKey, integer childKey, integer value returns nothing
native SaveReal takes hashtable table, integer parentKey, integer childKey, real value returns nothing
native SaveBoolean takes hashtable table, integer parentKey, integer childKey, boolean value returns nothing
native SaveStr takes hashtable table, integer parentKey, integer childKey, string value returns boolean
native SaveUnitHandle takes hashtable table, integer parentKey, integer childKey, unit whichUnit returns boolean
native SaveHashtableHandle takes hashtable table, integer parentKey, integer childKey, hashtable whichHashtable returns boolean
native LoadInteger takes hashtable table, integer parentKey, integer childKey returns integer
native LoadReal takes hashtable table, integer parentKey, integer childKey returns real
native LoadBoolean takes hashtable table, integer parentKey, integer childKey returns boolean
native LoadStr takes hashtable table, integer parentKey, integer childKey returns string
native LoadUnitHandle takes hashtable table, integer parentKey, integer childKey returns unit
native LoadHashtableHandle takes hashtable table, integer parentKey, integer childKey returns hashtable
constant native HaveSavedInteger takes hashtable table, integer parentKey, integer childKey returns boolean
constant native HaveSavedString takes hashtable table, integer parentKey, integer childKey returns boolean
constant native HaveSavedHandle takes hashtable table, integer parentKey, integer childKey returns boolean
native RemoveSavedInteger takes hashtable table, integer parentKey, integer childKey returns nothing
native RemoveSavedString takes hashtable table, integer parentKey, integer childKey returns nothing
native FlushParentHashtable takes hashtable table returns nothing
native FlushChildHashtable takes hashtable table, integer parentKey returns nothing
constant native GetHandleId takes handle h returns integer
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native CreateTimer takes nothing returns timer
native Player takes integer number returns player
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

fn int(it: &Interp<'_>, n: &str) -> i32 {
    match it.global(n) {
        Some(Value::Int(i)) => *i,
        o => panic!("{n} 应为整数，实际 {o:?}"),
    }
}

fn real(it: &Interp<'_>, n: &str) -> f32 {
    match it.global(n) {
        Some(Value::Real(v)) => *v,
        o => panic!("{n} 应为实数，实际 {o:?}"),
    }
}

fn boolean(it: &Interp<'_>, n: &str) -> bool {
    matches!(it.global(n), Some(Value::Bool(true)))
}

/// 全型往返：四标量 + 柄型（unit / 嵌套 hashtable）、负数键、双表隔离
#[test]
fn save_load_roundtrip_all_types() {
    let it = load(
        "
globals
hashtable a = null
hashtable b = null
unit u = null
hashtable inner = null
integer i_a = -1
real r_a = -1.0
boolean b_a = false
string s_ok = \"x\"
boolean unit_ok = false
boolean inner_ok = false
integer i_b = -1
boolean neg_ok = false
endglobals
function main takes nothing returns nothing
    set a = InitHashtable()
    set b = InitHashtable()
    set u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    set inner = InitHashtable()
    call SaveInteger(a, 1, 2, 42)
    call SaveReal(a, 1, 3, 0.5)
    call SaveBoolean(a, 1, 4, true)
    call SaveStr(a, 1, 5, \"dota\")
    call SaveUnitHandle(a, 2, 0, u)
    call SaveHashtableHandle(a, 3, 0, inner)
    call SaveInteger(b, 1, 2, 99)
    call SaveInteger(a, -7, -8, 7)
    set i_a = LoadInteger(a, 1, 2)
    set r_a = LoadReal(a, 1, 3)
    set b_a = LoadBoolean(a, 1, 4)
    set s_ok = LoadStr(a, 1, 5) == \"dota\"
    set unit_ok = LoadUnitHandle(a, 2, 0) == u
    set inner_ok = LoadHashtableHandle(a, 3, 0) == inner
    set i_b = LoadInteger(b, 1, 2)
    set neg_ok = LoadInteger(a, -7, -8) == 7
endfunction",
    );
    assert_eq!(int(&it, "i_a"), 42, "整数往返");
    assert_eq!(real(&it, "r_a"), 0.5, "实数往返");
    assert!(boolean(&it, "b_a"), "布尔往返");
    assert!(boolean(&it, "s_ok"), "字符串往返");
    assert!(boolean(&it, "unit_ok"), "unit 柄往返（逐句柄相等）");
    assert!(
        boolean(&it, "inner_ok"),
        "hashtable 柄可入 hashtable（嵌套）"
    );
    assert_eq!(int(&it, "i_b"), 99, "双表同键互不串");
    assert!(boolean(&it, "neg_ok"), "负数键合法");
}

/// 单槽单值型抹除：同键异型后存覆盖；异型读取答类型默认（不隐转）
#[test]
fn single_slot_type_erasure_and_defaults() {
    let it = load(
        "
globals
hashtable ht = null
integer i_after = -1
string s_after = \"x\"
real r_on_int = -1.0
integer i_missing = 1
real r_missing = 1.0
boolean b_missing = true
string s_missing = \"x\"
boolean h_missing = true
boolean have_after = false
boolean save_str_ok = false
boolean save_str_null = true
endglobals
function main takes nothing returns nothing
    set ht = InitHashtable()
    call SaveInteger(ht, 0, 0, 5)
    set save_str_ok = SaveStr(ht, 0, 0, \"over\")   // 同键异型：后存覆盖
    set i_after = LoadInteger(ht, 0, 0)
    set s_after = LoadStr(ht, 0, 0)
    set have_after = HaveSavedInteger(ht, 0, 0)
    call SaveInteger(ht, 0, 1, 7)
    set r_on_int = LoadReal(ht, 0, 1)               // 存 Int 取 Real → 0.0（不隐转）
    set i_missing = LoadInteger(ht, 9, 9)
    set r_missing = LoadReal(ht, 9, 9)
    set b_missing = LoadBoolean(ht, 9, 9)
    set s_missing = LoadStr(ht, 9, 9)
    set h_missing = LoadUnitHandle(ht, 9, 9) != null
    set save_str_null = SaveStr(null, 0, 0, \"x\")  // null 表 → false
endfunction",
    );
    assert_eq!(int(&it, "i_after"), 0, "覆盖后异型读取答默认");
    assert!(
        matches!(it.global("s_after"), Some(Value::Str(s)) if &**s == "over"),
        "同键后存者赢"
    );
    assert!(boolean(&it, "have_after"), "Have 只看槽不看型");
    assert_eq!(real(&it, "r_on_int"), 0.0, "int→real 不隐转");
    assert_eq!(int(&it, "i_missing"), 0, "缺键整型默认 0");
    assert_eq!(real(&it, "r_missing"), 0.0, "缺键实型默认 0.0");
    assert!(!boolean(&it, "b_missing"), "缺键布尔默认 false");
    assert!(
        matches!(it.global("s_missing"), Some(Value::Str(s)) if s.is_empty()),
        "缺键字符串默认空串"
    );
    assert!(!boolean(&it, "h_missing"), "缺键柄默认 null");
    assert!(boolean(&it, "save_str_ok"), "有效表 SaveStr 返 true");
    assert!(!boolean(&it, "save_str_null"), "null 表 SaveStr 返 false");
}

/// 删与 Flush：单槽删、亲键清（他亲存活）、整表清；语料签名实参序验证
#[test]
fn remove_and_flush_semantics() {
    let it = load(
        "
globals
hashtable ht = null
boolean have_removed = true
boolean p1_gone = true
boolean p2_alive = false
boolean all_gone = true
endglobals
function main takes nothing returns nothing
    set ht = InitHashtable()
    call SaveInteger(ht, 1, 1, 11)
    call SaveInteger(ht, 1, 2, 12)
    call SaveInteger(ht, 2, 1, 21)
    call RemoveSavedString(ht, 1, 2)               // 存的是 Int，按 String 删——槽删即删
    set have_removed = HaveSavedInteger(ht, 1, 2)
    call FlushChildHashtable(ht, 1)                // 清亲 1 的全部子键
    set p1_gone = HaveSavedInteger(ht, 1, 1)
    set p2_alive = HaveSavedInteger(ht, 2, 1)
    call FlushParentHashtable(ht)                  // 清整表（单参，语料签名）
    set all_gone = HaveSavedInteger(ht, 2, 1)
endfunction",
    );
    assert!(
        !boolean(&it, "have_removed"),
        "RemoveSaved 异型删也删得掉（槽判据）"
    );
    assert!(!boolean(&it, "p1_gone"), "FlushChild 清净该亲全部子键");
    assert!(boolean(&it, "p2_alive"), "他亲不受影响");
    assert!(!boolean(&it, "all_gone"), "FlushParent 清整表");
}

/// 句柄键惯用法（DotA 附加数据的正统姿势）：GetHandleId 喂键存取
#[test]
fn handle_key_idiom() {
    let it = load(
        "
globals
unit u = null
integer got = 0
integer tid = 0
endglobals
function main takes nothing returns nothing
    local hashtable ht = InitHashtable()
    set u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    set tid = GetHandleId(u)
    call SaveInteger(ht, tid, 0, 4242)
    set got = LoadInteger(ht, GetHandleId(u), 0)
endfunction",
    );
    assert!(int(&it, "tid") > 0, "单位句柄 id 为正");
    assert_eq!(int(&it, "got"), 4242, "GetHandleId 往返即同键");
}
