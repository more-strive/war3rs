//! ability 记账域测试：加减改查全链 / 重复与无效参 / 死单位保留 / 永久标记

use crate::{Interp, Value};

const NATIVES: &str = "
native UnitAddAbility takes unit whichUnit, integer abilityId returns boolean
native UnitRemoveAbility takes unit whichUnit, integer abilityId returns boolean
native UnitMakeAbilityPermanent takes unit whichUnit, boolean permanent, integer abilityId returns boolean
constant native GetUnitAbilityLevel takes unit whichUnit, integer abilcode returns integer
native SetUnitAbilityLevel takes unit whichUnit, integer abilcode, integer level returns integer
native IncUnitAbilityLevel takes unit whichUnit, integer abilcode returns integer
native DecUnitAbilityLevel takes unit whichUnit, integer abilcode returns integer
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native KillUnit takes unit whichUnit returns nothing
native RemoveUnit takes unit whichUnit returns nothing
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

fn boolean(it: &Interp<'_>, n: &str) -> bool {
    matches!(it.global(n), Some(Value::Bool(true)))
}

/// 加减改查全链：入表 1 级 → Set/Inc/Dec → Remove → 再删 false（DotA buff 面形）
#[test]
fn add_level_cycle_remove() {
    let it = load(
        "
globals
unit u = null
integer lv_fresh = -1
integer set_ret = -1
integer lv_after_set = -1
integer inc_ret = -1
integer dec_ret = -1
integer lv_after_remove = -1
boolean rm_ok = false
boolean rm_again = true
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    call UnitAddAbility(u, 'A000')
    set lv_fresh = GetUnitAbilityLevel(u, 'A000')
    set set_ret = SetUnitAbilityLevel(u, 'A000', 3)
    set lv_after_set = GetUnitAbilityLevel(u, 'A000')
    set inc_ret = IncUnitAbilityLevel(u, 'A000')
    set dec_ret = DecUnitAbilityLevel(u, 'A000')
    set rm_ok = UnitRemoveAbility(u, 'A000')
    set lv_after_remove = GetUnitAbilityLevel(u, 'A000')
    set rm_again = UnitRemoveAbility(u, 'A000')
endfunction",
    );
    assert_eq!(
        int(&it, "lv_fresh"),
        1,
        "入表即 1 级（对象数据未接线如实桩）"
    );
    assert_eq!(int(&it, "set_ret"), 3, "Set 成功答新等级");
    assert_eq!(int(&it, "lv_after_set"), 3);
    assert_eq!(int(&it, "inc_ret"), 4, "Inc 答增量后等级");
    assert_eq!(int(&it, "dec_ret"), 3, "Dec 答减量后等级");
    assert!(boolean(&it, "rm_ok"), "删在身的技能返 true");
    assert_eq!(int(&it, "lv_after_remove"), 0, "删后查询答 0");
    assert!(!boolean(&it, "rm_again"), "删不在身的技能返 false");
}

/// 重复加不动等级；多技能独立；四码不串
#[test]
fn add_existing_noop_and_multi_ability() {
    let it = load(
        "
globals
unit u = null
integer lv_kept = -1
integer lv_other = -1
integer lv_absent = 1
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    call UnitAddAbility(u, 'A000')
    call SetUnitAbilityLevel(u, 'A000', 2)
    call UnitAddAbility(u, 'A000')      // 重复加：不动等级
    call UnitAddAbility(u, 'B000')      // 第二个技能独立
    set lv_kept = GetUnitAbilityLevel(u, 'A000')
    set lv_other = GetUnitAbilityLevel(u, 'B000')
    set lv_absent = GetUnitAbilityLevel(u, 'C000')
endfunction",
    );
    assert_eq!(int(&it, "lv_kept"), 2, "重复加不重置等级");
    assert_eq!(int(&it, "lv_other"), 1, "第二技能独立入表 1 级");
    assert_eq!(int(&it, "lv_absent"), 0, "未加过的答 0");
}

/// 生命周期：死单位保留记账（引擎同构）；移除出表后一切归零/false
#[test]
fn dead_keeps_bookkeeping_removed_clears() {
    let it = load(
        "
globals
unit a = null
unit b = null
integer lv_dead = -1
integer lv_removed = 1
boolean add_dead_ok = false
boolean add_removed_ok = true
endglobals
function main takes nothing returns nothing
    set a = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    set b = CreateUnit(Player(0), 'hfoo', 1.0, 0.0, 0.0)
    call UnitAddAbility(a, 'A000')
    call KillUnit(a)
    set lv_dead = GetUnitAbilityLevel(a, 'A000')
    set add_dead_ok = UnitAddAbility(a, 'B000')   // 死单位也收记账
    call UnitAddAbility(b, 'A000')
    call RemoveUnit(b)
    set lv_removed = GetUnitAbilityLevel(b, 'A000')
    set add_removed_ok = UnitAddAbility(b, 'A000')
endfunction",
    );
    assert_eq!(int(&it, "lv_dead"), 1, "死亡不清技能记账");
    assert!(boolean(&it, "add_dead_ok"), "死单位可继续加（无生理闸）");
    assert_eq!(int(&it, "lv_removed"), 0, "出表后查询答 0");
    assert!(!boolean(&it, "add_removed_ok"), "出表后加答 false");
}

/// 防御面与下限：null/缺参、Set<1 拒绝、Dec 到 1 为下限、永久标记
#[test]
fn invalid_params_floor_and_permanent_flag() {
    let it = load(
        "
globals
unit u = null
integer set_zero_ret = 1
integer set_absent_ret = 1
integer dec_floor = -1
boolean perm_ok = false
boolean perm_absent = true
boolean add_null = true
integer lv_null = 1
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    call UnitAddAbility(u, 'A000')
    set set_zero_ret = SetUnitAbilityLevel(u, 'A000', 0)     // <1 拒绝
    set set_absent_ret = SetUnitAbilityLevel(u, 'C000', 2)   // 不在身空转
    set dec_floor = DecUnitAbilityLevel(u, 'A000')           // 1 → 下限 1
    set perm_ok = UnitMakeAbilityPermanent(u, true, 'A000')
    set perm_absent = UnitMakeAbilityPermanent(u, true, 'C000')
    set add_null = UnitAddAbility(null, 'A000')
    set lv_null = GetUnitAbilityLevel(null, 'A000')
endfunction",
    );
    assert_eq!(int(&it, "set_zero_ret"), 0, "Set 等级 <1 拒绝答 0");
    assert_eq!(int(&it, "set_absent_ret"), 0, "不在身的技能 Set 空转答 0");
    assert_eq!(int(&it, "dec_floor"), 1, "Dec 下限 1（不自动移除）");
    assert!(boolean(&it, "perm_ok"), "在身技能标记成功");
    assert!(!boolean(&it, "perm_absent"), "不在身技能标记失败");
    assert!(!boolean(&it, "add_null"), "null 单位加答 false");
    assert_eq!(int(&it, "lv_null"), 0, "null 单位查询答 0");
}

/// 观测读面（3.14 第二件）：ability_book / inventory_of——技能册添加序 +
/// 等级、背包槽序 + 4CC + 充能，脚本写进什么读回什么
#[test]
fn book_and_inventory_readback() {
    let it = load(
        "
globals
unit u = null
item a = null
item b = null
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    call UnitAddAbility(u, 'A000')
    call UnitAddAbility(u, 'A001')
    call SetUnitAbilityLevel(u, 'A001', 3)
    set a = CreateItem('cklg', 0.0, 0.0)
    set b = CreateItem('gold', 0.0, 0.0)
    call SetItemCharges(a, 3)
    call UnitAddItem(u, a)
    call UnitAddItem(u, b)
endfunction",
    );
    // 单位句柄：全局 u 直读（纯 VM 测试无世界桥——handle 是账面值即可）
    let h = match it.global("u") {
        Some(Value::Handle(h)) => *h,
        o => panic!("u 应为单位句柄，实际 {o:?}"),
    };
    let book = it.ability_book(h);
    assert_eq!(
        book,
        vec![
            (i32::from_be_bytes(*b"A000"), 1),
            (i32::from_be_bytes(*b"A001"), 3),
        ],
        "添加序 + 等级直读"
    );
    let inv = it.inventory_of(h);
    assert_eq!(inv.len(), 2, "两件入包");
    assert_eq!(
        inv[0],
        (0, i32::from_be_bytes(*b"cklg"), 3),
        "槽 0 首空槽进包 + 充能"
    );
    assert_eq!(inv[1], (1, i32::from_be_bytes(*b"gold"), 0), "槽 1");
}

/// Aspb 容器展开（279 刀）：UnitAddAbility(容器码) → 内含技能同步入册
/// （level=1，GetUnitAbilityLevel 可查）；UnitRemoveAbility(容器码) 对称
/// 连带拆除。独立再挂的内含码不受容器拆除影响（逐条挂摘语义保持）
#[test]
fn spellbook_contents_expand_and_teardown() {
    let mut it = load(
        "
globals
unit u = null
integer lv_book = -1
integer lv_inner = -1
integer lv_inner_after_rm = -1
integer lv_solo_after_rm = -1
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
endfunction
function probe takes nothing returns nothing
    call UnitAddAbility(u, 'A2WJ')
    set lv_book = GetUnitAbilityLevel(u, 'A2WJ')
    set lv_inner = GetUnitAbilityLevel(u, 'A2WO')
    call UnitRemoveAbility(u, 'A2WJ')
    set lv_inner_after_rm = GetUnitAbilityLevel(u, 'A2WO')
    // 独立再挂：内含码直挂不受容器生命周期影响
    call UnitAddAbility(u, 'A2WO')
    call UnitAddAbility(u, 'A2WJ')
    call UnitRemoveAbility(u, 'A2WJ')
    set lv_solo_after_rm = GetUnitAbilityLevel(u, 'A2WO')
endfunction",
    );
    // FF4 壳实证：A2WJ(Aspb) → DataA1 = A2WO——注入先于挂取（初始化
    // 参数纪律：桥 with_abilities 在 config/main 期注入）
    it.set_spellbook_contents(vec![(
        i32::from_be_bytes(*b"A2WJ"),
        vec![i32::from_be_bytes(*b"A2WO")],
    )]);
    it.call("probe").expect("probe");
    assert_eq!(int(&it, "lv_book"), 1, "容器本体入册");
    assert_eq!(int(&it, "lv_inner"), 1, "内含技能随容器展开入册");
    assert_eq!(
        int(&it, "lv_inner_after_rm"),
        0,
        "摘容器连带拆除内含（无独立挂时）"
    );
    assert_eq!(
        int(&it, "lv_solo_after_rm"),
        1,
        "独立再挂的内含码不随容器拆除误删"
    );
}
