//! hero 域测试：属性读写 / XP-等级双向重算 / Suspend 门 / 剥级 / 技能点

use super::*;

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
