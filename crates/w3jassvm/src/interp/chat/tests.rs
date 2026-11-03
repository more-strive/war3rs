//! chat 事件域测试：exact/prefix 判据 / 玩家隔离与注册序 / 上下文 / 事件外零值

use crate::{Handle, Interp, Value, PLAYER_BASE};

const NATIVES: &str = "
native TriggerRegisterPlayerChatEvent takes trigger whichTrigger, player whichPlayer, string chatMessageToDetect, boolean exactMatchOnly returns event
native CreateTrigger takes nothing returns trigger
native TriggerAddAction takes trigger whichTrigger, code actionFunc returns triggeraction
native TriggerExecute takes trigger whichTrigger returns nothing
constant native GetTriggerPlayer takes nothing returns player
constant native GetTriggerUnit takes nothing returns unit
constant native GetTriggerEventId takes nothing returns eventid
constant native GetEventPlayerChatString takes nothing returns string
constant native GetEventPlayerChatStringMatched takes nothing returns string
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

fn flag(it: &Interp<'_>, n: &str) -> bool {
    matches!(it.global(n), Some(Value::Bool(true)))
}

fn str_of(it: &Interp<'_>, n: &str) -> String {
    match it.global(n) {
        Some(Value::Str(s)) => s.to_string(),
        o => panic!("{n} 应为字符串，实际 {o:?}"),
    }
}

/// 匹配判据：exact 全等、非 exact 前缀——"-apem" 不命中 exact 的 "-ap"
/// （DotA 模式判别面：全等注册不吸前缀扩张串）
#[test]
fn exact_and_prefix_matching() {
    let mut it = load(
        "
globals
integer ap_hits = 0
integer load_hits = 0
endglobals
function OnAp takes nothing returns nothing
    set ap_hits = ap_hits + 1
endfunction
function OnLoad takes nothing returns nothing
    set load_hits = load_hits + 1
endfunction
function main takes nothing returns nothing
    local trigger t1 = CreateTrigger()
    local trigger t2 = CreateTrigger()
    call TriggerRegisterPlayerChatEvent(t1, Player(0), \"-ap\", true)
    call TriggerAddAction(t1, function OnAp)
    call TriggerRegisterPlayerChatEvent(t2, Player(0), \"-load\", false)
    call TriggerAddAction(t2, function OnLoad)
endfunction",
    );
    let p0 = Handle(PLAYER_BASE);
    it.fire_player_chat(p0, "-ap").expect("点火");
    assert_eq!(int(&it, "ap_hits"), 1, "exact 全等命中");
    it.fire_player_chat(p0, "-load 1234 5678").expect("点火");
    assert_eq!(int(&it, "load_hits"), 1, "前缀注册命中带参串");
    it.fire_player_chat(p0, "-apem").expect("点火");
    assert_eq!(
        int(&it, "ap_hits"),
        1,
        "exact 不吸前缀扩张串（-apem ≠ -ap）"
    );
    assert_eq!(int(&it, "load_hits"), 1, "无关串零命中");
    it.fire_player_chat(p0, "-AP").expect("点火");
    assert_eq!(int(&it, "ap_hits"), 1, "大小写敏感（社区共识档）");
}

/// 玩家隔离 + 注册序：他家玩家不触发；同玩家多条注册按注册序齐触发
#[test]
fn player_isolation_and_registration_order() {
    let mut it = load(
        "
globals
string log = \"\"
integer p1_hits = 0
endglobals
function A takes nothing returns nothing
    set log = log + \"1\"
endfunction
function B takes nothing returns nothing
    set log = log + \"2\"
endfunction
function P1 takes nothing returns nothing
    set p1_hits = p1_hits + 1
endfunction
function main takes nothing returns nothing
    local trigger t1 = CreateTrigger()
    local trigger t2 = CreateTrigger()
    local trigger t3 = CreateTrigger()
    call TriggerRegisterPlayerChatEvent(t1, Player(0), \"-go\", false)
    call TriggerAddAction(t1, function A)
    call TriggerRegisterPlayerChatEvent(t2, Player(0), \"-go\", false)
    call TriggerAddAction(t2, function B)
    call TriggerRegisterPlayerChatEvent(t3, Player(1), \"-go\", false)
    call TriggerAddAction(t3, function P1)
endfunction",
    );
    it.fire_player_chat(Handle(PLAYER_BASE), "-go")
        .expect("点火");
    assert_eq!(str_of(&it, "log"), "12", "同玩家两条注册按注册序齐触发");
    assert_eq!(int(&it, "p1_hits"), 0, "他家玩家不触发");
    it.fire_player_chat(Handle(PLAYER_BASE + 1), "-go")
        .expect("点火");
    assert_eq!(int(&it, "p1_hits"), 1, "注册玩家自己的串触发");
}

/// 上下文逐项：ChatString=实敲全串、Matched=注册串（官方注释语义）、
/// GetTriggerPlayer=注册玩家、无 Convert 常量族 → EventId/TriggerUnit null
#[test]
fn chat_context_reads() {
    let mut it = load(
        "
globals
boolean msg_ok = false
boolean matched_ok = false
boolean player_ok = false
boolean event_null = false
boolean unit_null = false
endglobals
function OnChat takes nothing returns nothing
    set msg_ok = GetEventPlayerChatString() == \"-load 1234\"
    set matched_ok = GetEventPlayerChatStringMatched() == \"-load\"
    set player_ok = GetTriggerPlayer() == Player(2)
    set event_null = GetTriggerEventId() == null
    set unit_null = GetTriggerUnit() == null
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    call TriggerRegisterPlayerChatEvent(t, Player(2), \"-load\", false)
    call TriggerAddAction(t, function OnChat)
endfunction",
    );
    it.fire_player_chat(Handle(PLAYER_BASE + 2), "-load 1234")
        .expect("点火");
    assert!(flag(&it, "msg_ok"), "ChatString = 实敲全串");
    assert!(flag(&it, "matched_ok"), "Matched = 注册串（非命中子串）");
    assert!(flag(&it, "player_ok"), "GetTriggerPlayer = 注册玩家");
    assert!(flag(&it, "event_null"), "chat 无常量族 → EventId null");
    assert!(flag(&it, "unit_null"), "GetTriggerUnit null");
}

/// 事件外读零值（constant native 语义）
#[test]
fn chat_reads_empty_out_of_context() {
    let it = load(
        "
globals
string msg = \"x\"
string matched = \"x\"
endglobals
function OnPlain takes nothing returns nothing
    set msg = GetEventPlayerChatString()
    set matched = GetEventPlayerChatStringMatched()
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    call TriggerAddAction(t, function OnPlain)
    call TriggerExecute(t)
endfunction",
    );
    assert_eq!(str_of(&it, "msg"), "");
    assert_eq!(str_of(&it, "matched"), "");
}
