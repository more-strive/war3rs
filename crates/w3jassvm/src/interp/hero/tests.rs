//! hero 域测试：属性读写 / XP-等级双向重算 / Suspend 门 / 剥级 / 技能点

use crate::{Interp, Value};

const NATIVES: &str = "
native Player takes integer number returns player
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native GetHeroStr takes unit whichHero, boolean includeBonuses returns integer
native SetHeroStr takes unit whichHero, integer newStr, boolean permanent returns nothing
native GetHeroAgi takes unit whichHero, boolean includeBonuses returns integer
native SetHeroAgi takes unit whichHero, integer newAgi, boolean permanent returns nothing
native GetHeroInt takes unit whichHero, boolean includeBonuses returns integer
native SetHeroInt takes unit whichHero, integer newInt, boolean permanent returns nothing
native GetHeroXP takes unit whichHero returns integer
native SetHeroXP takes unit whichHero, integer newXpVal, boolean showEyeCandy returns nothing
native AddHeroXP takes unit whichHero, integer xpToAdd, boolean showEyeCandy returns nothing
native SuspendHeroXP takes unit whichHero, boolean flag returns nothing
native IsSuspendedXP takes unit whichHero returns boolean
native SetHeroLevel takes unit whichHero, integer level, boolean showEyeCandy returns nothing
native GetHeroLevel takes unit whichHero returns integer
native UnitStripHeroLevel takes unit whichHero, integer howManyLevels returns boolean
native GetHeroSkillPoints takes unit whichHero returns integer
native UnitModifySkillPoints takes unit whichHero, integer skillPointDelta returns boolean
native GetHeroProperName takes unit whichHero returns string
native UnitAddAbility takes unit whichUnit, integer abilityId returns boolean
native UnitRemoveAbility takes unit whichUnit, integer abilityId returns boolean
native SetUnitAbilityLevel takes unit whichUnit, integer abilcode, integer level returns integer
native IncUnitAbilityLevel takes unit whichUnit, integer abilcode returns integer
native DecUnitAbilityLevel takes unit whichUnit, integer abilcode returns integer
native SelectHeroSkill takes unit whichHero, integer abilcode returns nothing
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

fn bool(it: &Interp<'_>, n: &str) -> bool {
    match it.global(n) {
        Some(Value::Bool(b)) => *b,
        o => panic!("{n} 应为布尔，实际 {o:?}"),
    }
}

fn string(it: &Interp<'_>, n: &str) -> String {
    match it.global(n) {
        Some(Value::Str(s)) => s.to_string(),
        o => panic!("{n} 应为字符串，实际 {o:?}"),
    }
}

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
    super::native(
        &mut it,
        "AddHeroXP",
        &[V::Handle(h), V::Int(1), V::Bool(false)],
        0,
    )
    .expect("native 分发")
    .expect("AddHeroXP");
    match super::native(&mut it, "GetHeroLevel", &[V::Handle(h)], 0)
        .expect("native 分发")
        .expect("GetHeroLevel")
    {
        V::Int(v) => assert_eq!(v, 2, "50 ≥ 新门槛 50 → 升 2 级"),
        o => panic!("GetHeroLevel 应为整数，实际 {o:?}"),
    }
}

const LEVEL_EVENT_SCRIPT: &str = "
native CreateTrigger takes nothing returns trigger
native ConvertUnitEvent takes integer i returns eventid
native ConvertPlayerUnitEvent takes integer i returns playerunitevent
native TriggerRegisterUnitEvent takes trigger t, unit u, eventid e returns event
native TriggerRegisterPlayerUnitEvent takes trigger t, player p, playerunitevent e returns event
native TriggerAddAction takes trigger t, code handlerFunc returns triggeraction
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer i returns player
native AddHeroXP takes unit whichHero, integer xpToAdd, boolean showEyeCandy returns nothing
native GetHeroLevel takes unit whichHero returns integer
globals
integer unit_level_events = 0
integer player_level_events = 0
integer main_done = 0
endglobals
function OnUnitLevel takes nothing returns nothing
    set unit_level_events = unit_level_events + 1
endfunction
function OnPlayerLevel takes nothing returns nothing
    set player_level_events = player_level_events + 1
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    local trigger u = CreateTrigger()
    local unit h = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    call TriggerRegisterUnitEvent(t, h, ConvertUnitEvent(78))
    call TriggerAddAction(t, function OnUnitLevel)
    call TriggerRegisterPlayerUnitEvent(u, Player(0), ConvertPlayerUnitEvent(41), null)
    call TriggerAddAction(u, function OnPlayerLevel)
    call AddHeroXP(h, 250, false)
    set main_done = 1
endfunction";

/// AddHeroXP 跨门槛 → 英雄升级事件双通道点火（78 单位级 / 41 玩家
/// 单位级，注册序）；未跨门槛不点火
#[test]
fn add_xp_fires_hero_level_events() {
    let it = load(LEVEL_EVENT_SCRIPT);
    assert_eq!(int(&it, "unit_level_events"), 1, "100 跨 L2 门槛一发");
    assert_eq!(int(&it, "player_level_events"), 1, "玩家单位级同步一发");
    assert_eq!(
        int(&it, "main_done"),
        1,
        "点火同步在 AddHeroXP 调用栈内，main 收尾照跑"
    );
}

// ---------------------------------------------------------------------------
// 3.5 提交 3：ReviveHero（纯 VM 面：翻活/满血/事件 83/46；世界重生归桥测试）
// ---------------------------------------------------------------------------

const REVIVE_SCRIPT: &str = "
native CreateTrigger takes nothing returns trigger
native ConvertUnitEvent takes integer i returns eventid
native ConvertPlayerUnitEvent takes integer i returns playerunitevent
native TriggerRegisterUnitEvent takes trigger t, unit u, eventid e returns event
native TriggerRegisterPlayerUnitEvent takes trigger t, player p, playerunitevent e returns event
native TriggerAddAction takes trigger t, code handlerFunc returns triggeraction
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer i returns player
native KillUnit takes unit whichUnit returns nothing
native ReviveHero takes unit whichHero, real x, real y, boolean doEyecandy returns boolean
native ConvertUnitState takes integer i returns unitstate
native GetUnitState takes unit whichUnit, unitstate whichUnitState returns real
native SetUnitState takes unit whichUnit, unitstate whichUnitState, real newVal returns nothing
globals
integer revive_events = 0
integer player_revive_events = 0
boolean revived = false
boolean revive_alive = false
real life_after = -1.0
unit h = null
unitstate LIFE = ConvertUnitState(0)
unitstate MAX_LIFE = ConvertUnitState(1)
endglobals
function OnRevive takes nothing returns nothing
    set revive_events = revive_events + 1
endfunction
function OnPlayerRevive takes nothing returns nothing
    set player_revive_events = player_revive_events + 1
endfunction
function DoRevive takes nothing returns nothing
    set revived = ReviveHero(h, 96.0, 96.0, false)
    set revive_alive = ReviveHero(h, 96.0, 96.0, false)
    set life_after = GetUnitState(h, LIFE)
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    local trigger u = CreateTrigger()
    set h = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    call TriggerRegisterUnitEvent(t, h, ConvertUnitEvent(83))
    call TriggerAddAction(t, function OnRevive)
    call TriggerRegisterPlayerUnitEvent(u, Player(0), ConvertPlayerUnitEvent(46), null)
    call TriggerAddAction(u, function OnPlayerRevive)
    call SetUnitState(h, MAX_LIFE, 500.0)
    call SetUnitState(h, LIFE, 500.0)
    call KillUnit(h)
endfunction";

/// 复活：死者翻活（life 回满）、双通道 83/46 各一发、活单位再复活如实
/// false；死亡事件只发一次（Kill 时）
#[test]
fn revive_hero_restores_and_fires() {
    let mut it = load(REVIVE_SCRIPT);
    it.call("DoRevive").expect("DoRevive");
    assert!(matches!(it.global("revived"), Some(Value::Bool(true))));
    assert!(
        matches!(it.global("revive_alive"), Some(Value::Bool(false))),
        "活单位拒复活"
    );
    assert_eq!(
        real(&it, "life_after"),
        500.0,
        "满血复活（SetUnitState 预置的 max）"
    );
    assert_eq!(
        int(&it, "revive_events"),
        1,
        "EVENT_UNIT_HERO_REVIVE_FINISH(83) 一发"
    );
    assert_eq!(
        int(&it, "player_revive_events"),
        1,
        "玩家单位级 46 同步一发"
    );
}

fn real(it: &Interp<'_>, n: &str) -> f32 {
    match it.global(n) {
        Some(Value::Real(v)) => *v,
        o => panic!("{n} 应为实数，实际 {o:?}"),
    }
}

/// 成长跟随（97 刀）：AddHeroXP 升级 → on_hero_stats 点火（成长后三围）
/// + VM max/当前随差量平移；SetHeroStr 直写同样点火；非英雄（未建档）不点
#[test]
fn growth_follows_backend_and_vm_state() {
    use std::cell::RefCell;
    use std::rc::Rc;
    // 假后端：hero_stats_changed 调用进共享日志；派生读数按
    // (max_life, max_mana) = (str×10, int×5) 映射——VM 侧同步算术可断言
    type StatsCall = (i32, f32, f32, f32); // (typeid, str, agi, int)
    struct StatsRecorder {
        log: Rc<RefCell<Vec<StatsCall>>>,
    }
    impl crate::SimBackend for StatsRecorder {
        fn spawn_unit(&mut self, _o: u8, _t: i32, _x: f32, _y: f32, _f: f32) -> u32 {
            1
        }
        fn advance(&mut self) {}
        fn unit_initial_state(&mut self, typeid: i32) -> Option<crate::UnitInitialState> {
            (typeid == i32::from_be_bytes(*b"Hamg")).then_some(crate::UnitInitialState {
                max_life: 100.0,
                max_mana: 0.0,
                initial_mana: 0.0,
                class: crate::UnitClassification {
                    is_hero: true,
                    ..Default::default()
                },
                hero: Some(crate::HeroSeed {
                    str: 14,
                    agi: 17,
                    int: 19,
                    str_growth: 1.8,
                    agi_growth: 1.0,
                    int_growth: 3.2,
                }),
                native_abilities: Vec::new(),
                point_value: 0,
                stock_units: Vec::new(),
            })
        }
        fn hero_stats_changed(
            &mut self,
            _w: u32,
            typeid: i32,
            s: f32,
            a: f32,
            i: f32,
        ) -> Option<(f32, f32)> {
            self.log.borrow_mut().push((typeid, s, a, i));
            Some((s * 10.0, i * 5.0))
        }
    }
    let src = "
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native AddHeroXP takes unit h, integer xp, boolean c returns nothing
native SetHeroStr takes unit h, integer s, boolean p returns nothing
native GetHeroStr takes unit h, boolean b returns integer
native GetHeroAgi takes unit h, boolean b returns integer
native GetHeroInt takes unit h, boolean b returns integer
native GetUnitState takes unit u, unitstate s returns real
native ConvertUnitState takes integer i returns unitstate
globals
unit h
unit plain
integer s0 = 0
integer s1 = 0
integer a1 = 0
integer i1 = 0
real life0 = 0.0
real life1 = 0.0
real max0 = 0.0
real max1 = 0.0
endglobals
function main takes nothing returns nothing
set h = CreateUnit(Player(0), 'Hamg', 0.0, 0.0, 0.0)
set plain = CreateUnit(Player(0), 'hfoo', 64.0, 64.0, 0.0)
set s0 = GetHeroStr(h, true)
set life0 = GetUnitState(h, ConvertUnitState(0))
set max0 = GetUnitState(h, ConvertUnitState(1))
call AddHeroXP(h, 1000, false)
set s1 = GetHeroStr(h, true)
set a1 = GetHeroAgi(h, true)
set i1 = GetHeroInt(h, true)
set life1 = GetUnitState(h, ConvertUnitState(0))
set max1 = GetUnitState(h, ConvertUnitState(1))
endfunction
function bump takes nothing returns nothing
call SetHeroStr(h, 30, true)
endfunction
";
    let prog = w3jass::parse(&format!("{NATIVES}\n{src}")).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    let log = Rc::new(RefCell::new(Vec::new()));
    it.set_sim_backend(Box::new(StatsRecorder { log: log.clone() }));
    it.call("main").expect("main");

    // 升级批 = 单次点火（三围为成长后终值）；非英雄 plain 无档案不点火
    assert_eq!(log.borrow().len(), 1, "AddHeroXP 一批一次（hfoo 不点）");
    let (tid, s, a, i) = log.borrow()[0];
    assert_eq!(tid, i32::from_be_bytes(*b"Hamg"));
    assert_eq!(
        (s as i32, a as i32, i as i32),
        (int(&it, "s1"), int(&it, "a1"), int(&it, "i1"))
    );
    assert!(
        int(&it, "s1") > int(&it, "s0"),
        "成长入账（14 → 14+⌊n×1.8⌋）"
    );

    // VM 读数同步：max = str×10（后端映射），当前随差量平移（出生满血 → 仍满血）
    assert_eq!(
        real(&it, "max1"),
        int(&it, "s1") as f32 * 10.0,
        "MAX_LIFE 换新"
    );
    assert_eq!(real(&it, "life1"), real(&it, "max1"), "满血单位升级仍满血");
    assert!(real(&it, "max1") > real(&it, "max0"));
    assert_eq!(real(&it, "life0"), 100.0, "出生 = 后端出生态 max");

    // SetHeroStr 直写 → 第二次点火（直写侧的世界同步由此闭环）
    it.call("bump").expect("bump");
    assert_eq!(log.borrow().len(), 2, "直写同样点火");
    assert_eq!(log.borrow()[1].1 as i32, 30, "直写值进钩");
}

/// revive 保成长（97 刀 seed 建档式）：升级 → 死 → 复活，三围/派生读数
/// 不回摆基值（此前 seed 覆写 = 抹回 14/17/19 的缝）
#[test]
fn revive_preserves_grown_stats() {
    struct Blank;
    impl crate::SimBackend for Blank {
        fn spawn_unit(&mut self, _o: u8, _t: i32, _x: f32, _y: f32, _f: f32) -> u32 {
            1
        }
        fn advance(&mut self) {}
        fn unit_initial_state(&mut self, typeid: i32) -> Option<crate::UnitInitialState> {
            (typeid == i32::from_be_bytes(*b"Hamg")).then_some(crate::UnitInitialState {
                max_life: 100.0,
                max_mana: 0.0,
                initial_mana: 0.0,
                class: crate::UnitClassification {
                    is_hero: true,
                    ..Default::default()
                },
                hero: Some(crate::HeroSeed {
                    str: 14,
                    agi: 17,
                    int: 19,
                    str_growth: 1.8,
                    agi_growth: 1.0,
                    int_growth: 3.2,
                }),
                native_abilities: Vec::new(),
                point_value: 0,
                stock_units: Vec::new(),
            })
        }
    }
    let src = "
native Player takes integer i returns player
native CreateUnit takes player p, integer t, real x, real y, real f returns unit
native AddHeroXP takes unit h, integer xp, boolean c returns nothing
native GetHeroStr takes unit h, boolean b returns integer
native KillUnit takes unit u returns nothing
native ReviveHero takes unit h, real x, real y, boolean c returns boolean
globals
integer grown = 0
integer revived = 0
endglobals
function main takes nothing returns nothing
local unit h = CreateUnit(Player(0), 'Hamg', 0.0, 0.0, 0.0)
call AddHeroXP(h, 1000, false)
set grown = GetHeroStr(h, true)
call KillUnit(h)
if ReviveHero(h, 0.0, 0.0, true) then
set revived = GetHeroStr(h, true)
endif
endfunction
";
    let prog = w3jass::parse(&format!("{NATIVES}\n{src}")).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    it.set_sim_backend(Box::new(Blank));
    it.call("main").expect("main");
    assert!(int(&it, "grown") > 14, "升级成长入账");
    assert_eq!(
        int(&it, "revived"),
        int(&it, "grown"),
        "复活不回摆（seed 建档式 + on_hero_stats 覆回）"
    );
}

/// 第二百零六刀：`SelectHeroSkill`（触发器快速学习）——首学入册 1 级 +
/// HERO_SKILL 双通道点火（GetLearnedSkill 上下文可读）+ 在册幂等不升级；
/// `engine_learn_skill` 首学分叉（玩家 + 按钮径：消点 + 入册 + 点火 +
/// 满级闸）；GetLearnedSkill 上下文外零值
#[test]
fn select_hero_skill_learns_and_fires() {
    let src = "
native CreateTrigger takes nothing returns trigger
native TriggerRegisterPlayerUnitEvent takes trigger whichTrigger, player whichPlayer, playerunitevent whichEvent, boolexpr filter returns nothing
native TriggerAddAction takes trigger whichTrigger, code actionFunc returns triggeraction
native ConvertPlayerUnitEvent takes integer i returns playerunitevent
native GetLearnedSkill takes nothing returns integer
native SelectHeroSkill takes unit whichHero, integer abilcode returns nothing
native GetUnitAbilityLevel takes unit whichUnit, integer abilcode returns integer
native GetHeroSkillPoints takes unit whichHero returns integer
globals
integer fired = 0
integer learned_code = -1
integer lv1 = -1
integer lv2 = -1
integer outside = -1
integer points_before = -1
integer points_after = -1
unit hero_handle = null
endglobals
function on_skill takes nothing returns nothing
    set fired = fired + 1
    set learned_code = GetLearnedSkill()
endfunction
function read_pts takes nothing returns nothing
    set points_before = GetHeroSkillPoints(hero_handle)
endfunction
function read_pts_after takes nothing returns nothing
    set points_after = GetHeroSkillPoints(hero_handle)
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    local unit h
    call TriggerRegisterPlayerUnitEvent(t, Player(0), ConvertPlayerUnitEvent(42), null)
    call TriggerAddAction(t, function on_skill)
    set h = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    call SelectHeroSkill(h, 'A000')
    set lv1 = GetUnitAbilityLevel(h, 'A000')
    call SelectHeroSkill(h, 'A000')
    set lv2 = GetUnitAbilityLevel(h, 'A000')
    set outside = GetLearnedSkill()
    set hero_handle = h
endfunction
";
    let mut it = load(src);
    assert_eq!(int(&it, "fired"), 1, "首学点火一次（幂等不重复）");
    assert_eq!(
        int(&it, "learned_code"),
        i32::from_be_bytes(*b"A000"),
        "GetLearnedSkill 事件内 = 技能码"
    );
    assert_eq!(int(&it, "lv1"), 1, "首学入册 1 级");
    assert_eq!(int(&it, "lv2"), 1, "在册幂等不升级（原版口径）");
    assert_eq!(int(&it, "outside"), 0, "上下文外零值");

    // engine 径（玩家 + 按钮）：首学入册 + 消点 + 点火；满级后拒。
    // 出生 1 点且 SelectHeroSkill 免费 → engine 首学前恰剩 1 点
    let h = match it.global("hero_handle") {
        Some(Value::Handle(h)) => *h,
        g => panic!("hero_handle：{g:?}"),
    };
    it.call("read_pts").unwrap();
    assert_eq!(int(&it, "points_before"), 1, "SelectHeroSkill 不消点");
    assert!(
        it.engine_learn_skill(h, i32::from_be_bytes(*b"A001"), 1, 1)
            .expect("engine_learn_skill"),
        "首学放行（cur=0 不再拒——realpush 根因修复）"
    );
    assert_eq!(int(&it, "fired"), 2, "engine 首学也点火");
    assert_eq!(
        int(&it, "learned_code"),
        i32::from_be_bytes(*b"A001"),
        "事件上下文是 engine 技能码"
    );
    it.call("read_pts_after").unwrap();
    assert_eq!(int(&it, "points_after"), 0, "engine 径消点");
    // 满级闸（max=1 已达）+ 无点闸（0 点）——拒且不再点火
    assert!(
        !it.engine_learn_skill(h, i32::from_be_bytes(*b"A001"), 1, 1)
            .expect("engine_learn_skill"),
        "已满级拒"
    );
    assert!(
        !it.engine_learn_skill(h, i32::from_be_bytes(*b"A002"), 1, 1)
            .expect("engine_learn_skill"),
        "无点拒（首学同样过点闸）"
    );
    assert_eq!(int(&it, "fired"), 2, "拒径不点火");
}

/// 技能三围层（属性加点刀）：Aamk 族阶梯随学/忘/升降级整表重算——
/// 五突变出口（Add/Remove/SetLevel/Inc|Dec + SelectHeroSkill 首学）、
/// 分臂不动（false 纯基值）、与装备层互不污染。
/// 阶梯注入序 = 生产序（config/main 前 set_ability_stats）
#[test]
fn skill_stats_layer_tracks_ladder_across_mutations() {
    let src = r#"
globals
unit h
integer base_s
integer after_add
integer after_set
integer after_dec
integer after_rm
integer after_sel
endglobals
function main takes nothing returns nothing
    set h = CreateUnit(Player(0), 'H000', 0.0, 0.0, 0.0)
    call SetHeroStr(h, 10, true)
    set base_s = GetHeroStr(h, false)
    call UnitAddAbility(h, 'Aamk')
    set after_add = GetHeroStr(h, true)
    call SetUnitAbilityLevel(h, 'Aamk', 3)
    set after_set = GetHeroStr(h, true)
    call DecUnitAbilityLevel(h, 'Aamk')
    set after_dec = GetHeroStr(h, true)
    call UnitRemoveAbility(h, 'Aamk')
    set after_rm = GetHeroStr(h, true)
    // SelectHeroSkill 首学出口（独立单位）：1 级阶梯
    set h = CreateUnit(Player(0), 'H001', 0.0, 0.0, 0.0)
    call SetHeroStr(h, 5, true)
    call SelectHeroSkill(h, 'Aamk')
    set after_sel = GetHeroStr(h, true)
endfunction
"#;
    let prog = w3jass::parse(&format!(
        "{NATIVES}
{src}"
    ))
    .expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    // Aamk 三级阶梯（agi,int,str——HeroAttributeBonus 字段序；本测只
    // 写 str 列，agi/int 恒 0 证「非本列不串」）
    it.set_ability_stats(vec![(
        i32::from_be_bytes(*b"Aamk"),
        vec![(0, 0, 3), (0, 0, 6), (0, 0, 9)],
    )]);
    it.load(units);
    it.init_globals().expect("全局初始化");
    it.call("main").expect("main");

    let g = |n: &str| match it.global(n) {
        Some(Value::Int(v)) => *v,
        o => panic!("{n} 应为整数，实际 {o:?}"),
    };
    assert_eq!(g("base_s"), 10, "分臂 false = 纯基值");
    assert_eq!(g("after_add"), 13, "Add 首学 1 级：基值+3");
    assert_eq!(g("after_set"), 19, "SetLevel 3 级：基值+9");
    assert_eq!(g("after_dec"), 16, "Dec 回 2 级：基值+6");
    assert_eq!(g("after_rm"), 10, "Remove 整表重算回退");
    assert_eq!(g("after_sel"), 8, "SelectHeroSkill 首学出口：5+3");
    // 合成读数（stats——世界派生链口径）同步三层
    let h2 = match it.global("h") {
        Some(Value::Handle(h)) => *h,
        _o => panic!("h 应为单位句柄"),
    };
    assert_eq!(
        it.hero_stats(h2).map(|s| s.0),
        Some(8),
        "stats() 三层合成含技能层"
    );
    assert_eq!(
        it.hero_base_stats(h2).map(|s| s.0),
        Some(5),
        "纯基值读回不含技能层"
    );
}
