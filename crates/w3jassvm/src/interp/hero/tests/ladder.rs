//! hero 域测试：属性读写 / XP-等级双向重算 / Suspend 门 / 剥级 / 技能点

use super::*;

/// 出生默认 + 属性读写：纯读也建档（level 1），属性默认 0，
/// includeBonuses/permanent 两臂同效（无 buff 层，假设档）
#[test]
fn birth_defaults_and_stats() {
    let it = load(
        "
globals
unit h = null
integer lvl0 = -1
integer xp0 = -1
integer str0 = -1
integer str_set = -1
integer str_nobonus = -1
integer agi = -1
integer int_ = -1
string name = \"?\"
integer null_lvl = -1
endglobals
function main takes nothing returns nothing
    set h = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    set lvl0 = GetHeroLevel(h)
    set xp0 = GetHeroXP(h)
    set str0 = GetHeroStr(h, true)
    call SetHeroStr(h, 15, true)
    set str_set = GetHeroStr(h, true)
    set str_nobonus = GetHeroStr(h, false)
    call SetHeroAgi(h, 14, false)
    call SetHeroInt(h, 13, true)
    set agi = GetHeroAgi(h, true)
    set int_ = GetHeroInt(h, true)
    set name = GetHeroProperName(h)
    set null_lvl = GetHeroLevel(null)
endfunction",
    );
    assert_eq!(int(&it, "lvl0"), 1, "出生等级 1（纯读也建档）");
    assert_eq!(int(&it, "xp0"), 0);
    assert_eq!(int(&it, "str0"), 0, "属性默认 0（基值喂数待 objdata）");
    assert_eq!(int(&it, "str_set"), 15);
    assert_eq!(int(&it, "str_nobonus"), 15, "includeBonuses 直通");
    assert_eq!(int(&it, "agi"), 14);
    assert_eq!(int(&it, "int_"), 13);
    assert_eq!(string(&it, "name"), "", "无名册数据暂空串");
    assert_eq!(int(&it, "null_lvl"), 0, "null 句柄答 0 不建档");
}

/// XP-等级双向重算：标准门槛表（100/300/…/4500@10/5500@11/30000@25），
/// 升降都生效，封顶 25，负值钳 0
#[test]
fn xp_level_curve_both_ways() {
    let it = load(
        "
globals
unit h = null
integer l2 = -1
integer l3 = -1
integer l1_back = -1
integer l25 = -1
integer l25_cap = -1
integer xp_kept = -1
integer xp_floor = -1
endglobals
function main takes nothing returns nothing
    set h = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    call AddHeroXP(h, 100, false)
    set l2 = GetHeroLevel(h)
    call AddHeroXP(h, 200, false)
    set l3 = GetHeroLevel(h)
    call SetHeroXP(h, 50, false)
    set l1_back = GetHeroLevel(h)
    call SetHeroXP(h, 30000, false)
    set l25 = GetHeroLevel(h)
    call AddHeroXP(h, 5000, false)
    set l25_cap = GetHeroLevel(h)
    call SetHeroLevel(h, 7, false)
    set xp_kept = GetHeroXP(h)
    call AddHeroXP(h, -99999, false)
    set xp_floor = GetHeroXP(h)
endfunction",
    );
    assert_eq!(int(&it, "l2"), 2, "100 XP → 级 2（门槛 100）");
    assert_eq!(int(&it, "l3"), 3, "300 XP → 级 3");
    assert_eq!(int(&it, "l1_back"), 1, "SetHeroXP 降级生效（双向重算）");
    assert_eq!(int(&it, "l25"), 25, "30000 XP → 级 25");
    assert_eq!(int(&it, "l25_cap"), 25, "封顶 25");
    assert_eq!(int(&it, "xp_kept"), 35000, "SetHeroLevel 不动 XP");
    assert_eq!(int(&it, "xp_floor"), 0, "负值钳 0 且降回级 1");
}

/// Suspend 门：只门 AddHeroXP，SetHeroXP 旁路（假设档）
#[test]
fn suspend_gates_add_only() {
    let it = load(
        "
globals
unit h = null
integer xp_after_add = -1
boolean sus = false
integer xp_after_set = -1
integer xp_after_resume = -1
endglobals
function main takes nothing returns nothing
    set h = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    call SuspendHeroXP(h, true)
    set sus = IsSuspendedXP(h)
    call AddHeroXP(h, 400, false)
    set xp_after_add = GetHeroXP(h)
    call SetHeroXP(h, 600, false)
    set xp_after_set = GetHeroXP(h)
    call SuspendHeroXP(h, false)
    call AddHeroXP(h, 100, false)
    set xp_after_resume = GetHeroXP(h)
endfunction",
    );
    assert!(bool(&it, "sus"));
    assert_eq!(int(&it, "xp_after_add"), 0, "Suspend 门 Add");
    assert_eq!(int(&it, "xp_after_set"), 600, "Set 旁路 Suspend（假设档）");
    assert_eq!(int(&it, "xp_after_resume"), 700);
}

/// 剥级：目标 max(1, L-n)，XP 归到新级门槛；剥 ≥1 级答 true，否则 false
#[test]
fn strip_levels() {
    let it = load(
        "
globals
unit h = null
boolean s2 = false
integer lvl3 = -1
integer xp3 = -1
boolean s_floor = false
integer lvl1 = -1
integer xp1 = -1
boolean s0 = false
boolean s_at1 = false
endglobals
function main takes nothing returns nothing
    set h = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    call SetHeroXP(h, 1000, false)
    set s2 = UnitStripHeroLevel(h, 2)
    set lvl3 = GetHeroLevel(h)
    set xp3 = GetHeroXP(h)
    set s_floor = UnitStripHeroLevel(h, 99)
    set lvl1 = GetHeroLevel(h)
    set xp1 = GetHeroXP(h)
    set s0 = UnitStripHeroLevel(h, 0)
    set s_at1 = UnitStripHeroLevel(h, 3)
endfunction",
    );
    assert!(bool(&it, "s2"));
    assert_eq!(int(&it, "lvl3"), 3, "级 5 剥 2 → 3");
    assert_eq!(int(&it, "xp3"), 300, "XP 归到级 3 门槛");
    assert!(bool(&it, "s_floor"));
    assert_eq!(int(&it, "lvl1"), 1);
    assert_eq!(int(&it, "xp1"), 0);
    assert!(!bool(&it, "s0"), "剥 0 级答 false");
    assert!(!bool(&it, "s_at1"), "级 1 无可剥答 false");
}

/// 技能点：增减与拒绝（结果 <0 拒改答 false）。出生 1 点（179 刀）——
/// 底数随语义更新：出生 0 → +3 = 3 旧断言随之翻为 1 + 3 = 4
#[test]
fn skill_points_modify() {
    let it = load(
        "
globals
unit h = null
integer sp_birth = -1
boolean up = false
integer sp3 = -1
boolean down_reject = false
integer sp_kept = -1
boolean down_ok = false
integer sp0 = -1
endglobals
function main takes nothing returns nothing
    set h = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    set sp_birth = GetHeroSkillPoints(h)
    set up = UnitModifySkillPoints(h, 3)
    set sp3 = GetHeroSkillPoints(h)
    set down_reject = UnitModifySkillPoints(h, -5)
    set sp_kept = GetHeroSkillPoints(h)
    set down_ok = UnitModifySkillPoints(h, -3)
    set sp0 = GetHeroSkillPoints(h)
endfunction",
    );
    assert_eq!(int(&it, "sp_birth"), 1, "出生即 1 点（179 刀）");
    assert!(bool(&it, "up"));
    assert_eq!(int(&it, "sp3"), 4, "出生 1 + 3");
    assert!(!bool(&it, "down_reject"), "-5 越底拒改（1+3-5<0）");
    assert_eq!(int(&it, "sp_kept"), 4);
    assert!(bool(&it, "down_ok"));
    assert_eq!(int(&it, "sp0"), 1);
}

/// 升级赠点（179 刀）：每升 1 级 +1（AddHeroXP 与 SetHeroLevel 同径），
/// 出生 1 点为底；XP 降级不回收（与三围「降级不缩」同假设档）
#[test]
fn skill_points_granted_on_levelup() {
    let it = load(
        "
globals
unit h = null
integer sp_birth = -1
integer lvl5 = -1
integer sp5 = -1
boolean spent = false
integer sp4 = -1
integer lvl_back = -1
integer sp_kept = -1
endglobals
function main takes nothing returns nothing
    set h = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    set sp_birth = GetHeroSkillPoints(h)
    call AddHeroXP(h, 1000, false)
    set lvl5 = GetHeroLevel(h)
    set sp5 = GetHeroSkillPoints(h)
    set spent = UnitModifySkillPoints(h, -1)
    set sp4 = GetHeroSkillPoints(h)
    call SetHeroXP(h, 0, false)
    set lvl_back = GetHeroLevel(h)
    set sp_kept = GetHeroSkillPoints(h)
endfunction",
    );
    assert_eq!(int(&it, "sp_birth"), 1, "出生 1 点");
    assert_eq!(
        int(&it, "lvl5"),
        5,
        "1000 XP → 级 5（门槛 1000，L6 需 1500）"
    );
    assert_eq!(int(&it, "sp5"), 5, "出生 1 + 升 4 级各 +1");
    assert!(bool(&it, "spent"));
    assert_eq!(int(&it, "sp4"), 4);
    assert_eq!(int(&it, "lvl_back"), 1, "XP 归 0 降回级 1");
    assert_eq!(int(&it, "sp_kept"), 4, "降级不回收（假设档）");
}

/// 大整数参数往返（第三十二刀批量修回归锁）：as_num() 经 f32 在 2^24
/// 之上吞低位——SetHeroXP(16777217) 必须原样读回（坏写法会得 16777216）
#[test]
fn large_int_params_survive() {
    let it = load(
        "
globals
unit h = null
integer xp_big = -1
integer str_big = -1
endglobals
function main takes nothing returns nothing
    set h = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    call SetHeroXP(h, 16777217, false)
    set xp_big = GetHeroXP(h)
    call SetHeroStr(h, 16777216, true)
    set str_big = GetHeroStr(h, true)
endfunction",
    );
    assert_eq!(int(&it, "xp_big"), 16777217, "XP 大值不经 f32");
    assert_eq!(int(&it, "str_big"), 16777216, "属性大值原样");
}

// ---------------------------------------------------------------------------
// 3.5 提交 2：门槛表换装 + 升级点火（78/41 双通道）
// ---------------------------------------------------------------------------

const OVERRIDE_SCRIPT: &str = "
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer i returns player
native AddHeroXP takes unit whichHero, integer xpToAdd, boolean showEyeCandy returns nothing
native GetHeroLevel takes unit whichHero returns integer
globals
unit h = null
integer lv = 1
endglobals
function main takes nothing returns nothing
    set h = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    call AddHeroXP(h, 49, false)
    set lv = GetHeroLevel(h)
endfunction";

/// 门槛表换装（set_hero_xp_thresholds）：NeedHeroXP 口径 24 值覆盖
/// [2]..=[25] 位，双向重算按新表走

#[test]
fn threshold_override_relevels() {
    let prog = w3jass::parse(OVERRIDE_SCRIPT).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    it.set_hero_xp_thresholds(&[50, 150]);
    it.call("main").expect("main");
    assert_eq!(int(&it, "lv"), 1, "49 < 50 不升级");
    // 经宿主授予端同径再 +1（grant_xp 与 AddHeroXP 共路径）
    let h = match it.global("h") {
        Some(Value::Handle(h)) => *h,
        o => panic!("h 应为单位句柄，实际 {o:?}"),
    };
    use crate::Value as V;
    super::super::native(
        &mut it,
        "AddHeroXP",
        &[V::Handle(h), V::Int(1), V::Bool(false)],
        0,
    )
    .expect("native 分发")
    .expect("AddHeroXP");
    match super::super::native(&mut it, "GetHeroLevel", &[V::Handle(h)], 0)
        .expect("native 分发")
        .expect("GetHeroLevel")
    {
        V::Int(v) => assert_eq!(v, 2, "50 ≥ 新门槛 50 → 升 2 级"),
        o => panic!("GetHeroLevel 应为整数，实际 {o:?}"),
    }
}
