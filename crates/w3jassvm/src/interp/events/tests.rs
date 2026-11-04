//! 事件域模块测试（随模块走，§4.1 的 foo.rs + foo/tests.rs 布局）

use crate::{Interp, SpellCtx, SpellPhase, Value};

const NATIVES: &str = "
constant native ConvertUnitEvent takes integer i returns unitevent
constant native ConvertPlayerUnitEvent takes integer i returns playerunitevent
native CreateTrigger takes nothing returns trigger
native DestroyTrigger takes trigger whichTrigger returns nothing
native DisableTrigger takes trigger whichTrigger returns nothing
native TriggerAddAction takes trigger whichTrigger, code actionFunc returns triggeraction
native TriggerExecute takes trigger whichTrigger returns nothing
native TriggerRegisterUnitEvent takes trigger whichTrigger, unit whichUnit, unitevent whichEvent returns event
native TriggerRegisterPlayerUnitEvent takes trigger whichTrigger, player whichPlayer, playerunitevent whichPlayerUnitEvent, boolexpr filter returns event
constant native GetTriggerUnit takes nothing returns unit
constant native GetTriggerPlayer takes nothing returns player
constant native GetTriggerEventId takes nothing returns eventid
constant native GetSpellAbilityId takes nothing returns integer
constant native GetSpellAbilityUnit takes nothing returns unit
constant native GetSpellAbility takes nothing returns ability
constant native GetSpellTargetUnit takes nothing returns unit
constant native GetSpellTargetItem takes nothing returns item
constant native GetSpellTargetDestructable takes nothing returns destructable
constant native GetSpellTargetX takes nothing returns real
constant native GetSpellTargetY takes nothing returns real
constant native GetSpellTargetLoc takes nothing returns location
constant native GetLocationX takes location whichLocation returns real
constant native GetLocationY takes location whichLocation returns real
native Filter takes code func returns filterfunc
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native KillUnit takes unit whichUnit returns nothing
native RemoveUnit takes unit whichUnit returns nothing
native Player takes integer number returns player
native GetPlayerId takes player whichPlayer returns integer
constant native GetOwningPlayer takes unit whichUnit returns player
native I2S takes integer i returns string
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

fn flag(it: &Interp<'_>, n: &str) -> bool {
    match it.global(n) {
        Some(Value::Bool(b)) => *b,
        o => panic!("{n} 应为布尔，实际 {o:?}"),
    }
}

/// 双通道注册齐发：单位级 + 玩家单位级各触发一次，上下文逐项对表——
/// GetTriggerUnit / GetTriggerEventId（= 注册常量句柄）/ 单位级
/// GetTriggerPlayer 为 null / filter 内可见当事单位 / 触发序 1→2
#[test]
fn death_fires_both_channels_with_context() {
    let it = load(
        "
globals
unit u = null
unitevent EVT_DEATH = null
playerunitevent PEVT_DEATH = null
integer unit_hits = 0
integer player_hits = 0
integer order = 0
boolean unit_ok = false
boolean unit_event_ok = false
boolean unit_player_null = false
boolean player_event_ok = false
integer owner_id = -1
boolean filter_saw_unit = false
endglobals
function DeathFilter takes nothing returns boolean
set filter_saw_unit = GetTriggerUnit() == u
return true
endfunction
function OnUnitDeath takes nothing returns nothing
set unit_hits = unit_hits + 1
set order = order * 10 + 1
set unit_ok = GetTriggerUnit() == u
set unit_event_ok = GetTriggerEventId() == EVT_DEATH
set unit_player_null = GetTriggerPlayer() == null
endfunction
function OnPlayerUnitDeath takes nothing returns nothing
set player_hits = player_hits + 1
set order = order * 10 + 2
set player_event_ok = GetTriggerEventId() == PEVT_DEATH
set owner_id = GetPlayerId(GetTriggerPlayer())
endfunction
function main takes nothing returns nothing
local trigger t1 = CreateTrigger()
local trigger t2 = CreateTrigger()
set u = CreateUnit(Player(2), 'hfoo', 0.0, 0.0, 0.0)
set EVT_DEATH = ConvertUnitEvent(53)
set PEVT_DEATH = ConvertPlayerUnitEvent(20)
call TriggerRegisterUnitEvent(t1, u, EVT_DEATH)
call TriggerAddAction(t1, function OnUnitDeath)
call TriggerRegisterPlayerUnitEvent(t2, Player(2), PEVT_DEATH, Filter(function DeathFilter))
call TriggerAddAction(t2, function OnPlayerUnitDeath)
call KillUnit(u)
endfunction",
    );
    assert_eq!(int(&it, "unit_hits"), 1);
    assert_eq!(int(&it, "player_hits"), 1);
    assert_eq!(int(&it, "order"), 12, "单位级先于玩家单位级（假设档）");
    assert!(flag(&it, "unit_ok"), "GetTriggerUnit = 当事单位");
    // GetTriggerEventId = 注册所用常量句柄（脚本惯用法：与全局常量 == 成立）
    assert!(
        flag(&it, "unit_event_ok"),
        "GetTriggerEventId = 注册常量句柄"
    );
    assert!(
        flag(&it, "unit_player_null"),
        "单位级事件 GetTriggerPlayer 为 null"
    );
    assert!(flag(&it, "player_event_ok"));
    assert_eq!(int(&it, "owner_id"), 2, "玩家单位级答注册玩家");
    assert!(flag(&it, "filter_saw_unit"), "filter 内可见当事单位");
}

/// 三道门各自拦住：filter false 整体不跑、disabled 触发器不发、
/// 他人玩家的注册不接本主单位
#[test]
fn gates_block_firing() {
    let it = load(
        "
globals
integer hits = 0
integer other_hits = 0
endglobals
function Hit takes nothing returns nothing
set hits = hits + 1
endfunction
function OtherHit takes nothing returns nothing
set other_hits = other_hits + 1
endfunction
function NoPass takes nothing returns boolean
return false
endfunction
function main takes nothing returns nothing
local unit u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
local trigger t1 = CreateTrigger()
local trigger t2 = CreateTrigger()
local trigger t3 = CreateTrigger()
call TriggerRegisterPlayerUnitEvent(t1, Player(0), ConvertPlayerUnitEvent(20), Filter(function NoPass))
call TriggerAddAction(t1, function Hit)
call TriggerRegisterUnitEvent(t2, u, ConvertUnitEvent(53))
call TriggerAddAction(t2, function Hit)
call DisableTrigger(t2)
call TriggerRegisterPlayerUnitEvent(t3, Player(1), ConvertPlayerUnitEvent(20), null)
call TriggerAddAction(t3, function OtherHit)
call KillUnit(u)
endfunction",
    );
    assert_eq!(int(&it, "hits"), 0, "filter false 与 disabled 都拦住");
    assert_eq!(
        int(&it, "other_hits"),
        0,
        "Player(1) 的注册不接 Player(0) 的单位"
    );
}

/// 只发一次：已死再 Kill 不重发；非死亡码注册无源不发；RemoveUnit 不是死亡
#[test]
fn death_fires_once_and_only_on_transition() {
    let it = load(
        "
globals
integer hits = 0
endglobals
function Hit takes nothing returns nothing
set hits = hits + 1
endfunction
function main takes nothing returns nothing
local unit u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
local unit v = CreateUnit(Player(0), 'hfoo', 1.0, 1.0, 0.0)
local trigger t = CreateTrigger()
local trigger td = CreateTrigger()
call TriggerRegisterUnitEvent(t, u, ConvertUnitEvent(53))
call TriggerAddAction(t, function Hit)
call TriggerRegisterUnitEvent(td, u, ConvertUnitEvent(52))
call TriggerAddAction(td, function Hit)
call KillUnit(u)
call KillUnit(u)
call TriggerRegisterUnitEvent(t, v, ConvertUnitEvent(53))
call RemoveUnit(v)
endfunction",
    );
    assert_eq!(
        int(&it, "hits"),
        1,
        "死亡一次；重复 Kill 不重发；码 52（DAMAGED）无源不发；Remove 不发"
    );
}

/// 嵌套击杀在当前回调内同步再入（快照制：迭代中改表不炸，序可推）
#[test]
fn nested_kill_reenters_synchronously() {
    let it = load(
        "
globals
unit u = null
unit other = null
integer hits = 0
string log = \"\"
endglobals
function OnDeath takes nothing returns nothing
set hits = hits + 1
set log = log + I2S(hits)
if GetTriggerUnit() == u then
    call KillUnit(other)
endif
endfunction
function main takes nothing returns nothing
local trigger t = CreateTrigger()
set u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
set other = CreateUnit(Player(0), 'hfoo', 5.0, 5.0, 0.0)
call TriggerRegisterUnitEvent(t, u, ConvertUnitEvent(53))
call TriggerRegisterUnitEvent(t, other, ConvertUnitEvent(53))
call TriggerAddAction(t, function OnDeath)
call KillUnit(u)
endfunction",
    );
    assert_eq!(int(&it, "hits"), 2, "嵌套击杀同步再入");
    assert_eq!(
        match it.global("log") {
            Some(Value::Str(s)) => s.to_string(),
            o => panic!("{o:?}"),
        },
        "12",
        "外层先记账 1，嵌套层 2——调用栈深度优先"
    );
}

/// 施法五相位：双通道齐发（单位级先、玩家单位级后）、上下文逐项对表、
/// 相位不串道（只发 Effect 时 Channel 注册不跑）——Rust 侧经公开入口点火
#[test]
fn spell_event_dual_channel_full_context() {
    let mut it = load(
        "
globals
unit caster = null
unit victim = null
unitevent EVT_EFFECT = null
unitevent EVT_CHANNEL = null
playerunitevent PEVT_EFFECT = null
string log = \"\"
boolean abil_ok = false
boolean target_ok = false
boolean caster_ok = false
boolean xy_ok = false
boolean event_ok = false
boolean filter_saw = false
endglobals
function SpellFilter takes nothing returns boolean
    set filter_saw = GetTriggerUnit() == caster and GetSpellAbilityId() == 'A000'
    return true
endfunction
function OnUnitSpell takes nothing returns nothing
    set log = log + \"U\"
    set abil_ok = GetSpellAbilityId() == 'A000'
    set target_ok = GetSpellTargetUnit() == victim
    set caster_ok = GetSpellAbilityUnit() == caster
    set xy_ok = GetSpellTargetX() == 12.5 and GetSpellTargetY() == -7.25
    set event_ok = GetTriggerEventId() == EVT_EFFECT
endfunction
function OnPlayerSpell takes nothing returns nothing
    set log = log + \"P\"
endfunction
function OnChannel takes nothing returns nothing
    set log = log + \"C\"
endfunction
function main takes nothing returns nothing
    local trigger t1 = CreateTrigger()
    local trigger t2 = CreateTrigger()
    local trigger t3 = CreateTrigger()
    set caster = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    set victim = CreateUnit(Player(1), 'hfoo', 5.0, 5.0, 0.0)
    set EVT_EFFECT = ConvertUnitEvent(291)
    set EVT_CHANNEL = ConvertUnitEvent(289)
    set PEVT_EFFECT = ConvertPlayerUnitEvent(274)
    call TriggerRegisterUnitEvent(t1, caster, EVT_EFFECT)
    call TriggerAddAction(t1, function OnUnitSpell)
    call TriggerRegisterPlayerUnitEvent(t2, Player(0), PEVT_EFFECT, Filter(function SpellFilter))
    call TriggerAddAction(t2, function OnPlayerSpell)
    call TriggerRegisterUnitEvent(t3, caster, EVT_CHANNEL)
    call TriggerAddAction(t3, function OnChannel)
endfunction",
    );
    let victim = match it.global("victim") {
        Some(Value::Handle(h)) => *h,
        o => panic!("{o:?}"),
    };
    let caster = match it.global("caster") {
        Some(Value::Handle(h)) => *h,
        o => panic!("{o:?}"),
    };
    it.fire_spell_event(
        caster,
        SpellPhase::Effect,
        SpellCtx {
            ability: i32::from_be_bytes(*b"A000"),
            target_unit: Some(victim),
            x: 12.5,
            y: -7.25,
            ..Default::default()
        },
    )
    .expect("点火");
    assert_eq!(
        match it.global("log") {
            Some(Value::Str(s)) => s.to_string(),
            o => panic!("{o:?}"),
        },
        "UP",
        "单位级先、玩家单位级后；Channel 相位不串道"
    );
    assert!(flag(&it, "abil_ok"), "GetSpellAbilityId = 4CC");
    assert!(flag(&it, "target_ok"), "GetSpellTargetUnit");
    assert!(flag(&it, "caster_ok"), "GetSpellAbilityUnit = 施法者");
    assert!(flag(&it, "xy_ok"), "GetSpellTargetX/Y");
    assert!(flag(&it, "event_ok"), "GetTriggerEventId = 注册常量句柄");
    assert!(flag(&it, "filter_saw"), "filter 内施法上下文可见");
}

/// 施法上下文外全零值：普通触发器动作里 GetSpell* 族答 0/null
#[test]
fn spell_reads_zero_out_of_context() {
    let it = load(
        "
globals
integer abil = 1
real x = 1.0
boolean tgt = true
boolean loc_null = false
endglobals
function OnPlain takes nothing returns nothing
    set abil = GetSpellAbilityId()
    set x = GetSpellTargetX()
    set tgt = GetSpellTargetUnit() != null
    set loc_null = GetSpellTargetLoc() == null
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    call TriggerAddAction(t, function OnPlain)
    call TriggerExecute(t)
endfunction",
    );
    assert_eq!(int(&it, "abil"), 0);
    assert!(
        matches!(it.global("x"), Some(Value::Real(0.0))),
        "上下文外 X 答 0.0"
    );
    assert!(!flag(&it, "tgt"), "上下文外目标答 null");
    assert!(flag(&it, "loc_null"), "上下文外 Loc 答 null");
}

/// GetSpellTargetLoc 每调产新 location（引擎同构：脚本自行销毁）
#[test]
fn spell_target_loc_fresh_location() {
    let mut it = load(
        "
globals
unit caster = null
location l1 = null
location l2 = null
real lx = 1.0
real ly = 1.0
boolean fresh = true
endglobals
function OnSpell takes nothing returns nothing
    set l1 = GetSpellTargetLoc()
    set l2 = GetSpellTargetLoc()
    set lx = GetLocationX(l1)
    set ly = GetLocationY(l1)
    set fresh = l1 != l2
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    set caster = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    call TriggerRegisterUnitEvent(t, caster, ConvertUnitEvent(291))
    call TriggerAddAction(t, function OnSpell)
endfunction",
    );
    let caster = match it.global("caster") {
        Some(Value::Handle(h)) => *h,
        o => panic!("{o:?}"),
    };
    it.fire_spell_event(
        caster,
        SpellPhase::Effect,
        SpellCtx {
            ability: i32::from_be_bytes(*b"A000"),
            x: 3.5,
            y: -2.5,
            ..Default::default()
        },
    )
    .expect("点火");
    assert!(
        matches!(it.global("lx"), Some(Value::Real(3.5))),
        "location 携施法上下文坐标"
    );
    assert!(
        matches!(it.global("ly"), Some(Value::Real(-2.5))),
        "location 携施法上下文坐标"
    );
    assert!(flag(&it, "fresh"), "两次调用产两个 location");
}

// ---------------------------------------------------------------------------
// 五十五刀：GetKillingUnit——伤害链击杀带 source，自杀路径 null
// ---------------------------------------------------------------------------

#[test]
fn damage_kill_exposes_killing_unit() {
    let it = load(
        "
native CreateTrigger takes nothing returns trigger
native ConvertUnitEvent takes integer i returns eventid
native TriggerRegisterUnitEvent takes trigger t, unit u, eventid e returns event
native TriggerAddAction takes trigger t, code handlerFunc returns triggeraction
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer i returns player
native UnitDamageTarget takes unit source, unit target, real amount, boolean attack, boolean ranged, attacktype at, damagetype dt, weapontype wt returns boolean
native GetKillingUnit takes nothing returns unit
globals
integer deaths = 0
boolean killer_ok = false
boolean killer_null_by_default = true
unit attacker = null
endglobals
function OnDeath takes nothing returns nothing
    set deaths = deaths + 1
    set killer_ok = GetKillingUnit() == attacker
endfunction
function main takes nothing returns nothing
    local unit victim = CreateUnit(Player(1), 'hfoo', 32.0, 0.0, 0.0)
    local trigger t = CreateTrigger()
    set attacker = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    call TriggerRegisterUnitEvent(t, victim, ConvertUnitEvent(53))
    call TriggerAddAction(t, function OnDeath)
    set killer_null_by_default = GetKillingUnit() == null
    call UnitDamageTarget(attacker, victim, 999.0, true, false, null, null, null)
endfunction",
    );
    assert_eq!(int(&it, "deaths"), 1);
    assert!(flag(&it, "killer_ok"), "伤害链击杀：GetKillingUnit == 来源");
    assert!(flag(&it, "killer_null_by_default"), "事件外读 null");
}

// ---------------------------------------------------------------------------
// GetDyingUnit——死亡通道带临终单位（= 当事单位），伤害链/状态写入同值，
// 事件外与升级/复活通道 null（killer 五十五刀同构）
// ---------------------------------------------------------------------------

#[test]
fn death_event_exposes_dying_unit() {
    let it = load(
        "
native CreateTrigger takes nothing returns trigger
native ConvertUnitEvent takes integer i returns eventid
native TriggerRegisterUnitEvent takes trigger t, unit u, eventid e returns event
native TriggerAddAction takes trigger t, code handlerFunc returns triggeraction
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer i returns player
native UnitDamageTarget takes unit source, unit target, real amount, boolean attack, boolean ranged, attacktype at, damagetype dt, weapontype wt returns boolean
native KillUnit takes unit u returns nothing
native GetDyingUnit takes nothing returns unit
globals
integer deaths = 0
boolean dying_ok = false
boolean dying_null_by_default = true
unit victim = null
endglobals
function OnDeath takes nothing returns nothing
    set deaths = deaths + 1
    set dying_ok = GetDyingUnit() == victim
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    set victim = CreateUnit(Player(1), 'hfoo', 32.0, 0.0, 0.0)
    call TriggerRegisterUnitEvent(t, victim, ConvertUnitEvent(53))
    call TriggerAddAction(t, function OnDeath)
    set dying_null_by_default = GetDyingUnit() == null
    call KillUnit(victim)
endfunction",
    );
    assert_eq!(int(&it, "deaths"), 1);
    assert!(flag(&it, "dying_ok"), "死亡通道：GetDyingUnit == 临终单位");
    assert!(flag(&it, "dying_null_by_default"), "事件外读 null");
}
