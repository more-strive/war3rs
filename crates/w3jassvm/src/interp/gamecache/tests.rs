//! gamecache 域测试：存读默认 / 型抹除 / Sync no-op / Have 型盲 / 三级冲洗

use crate::{Interp, Value};

const NATIVES: &str = "
native InitGameCache takes string campaignFile returns gamecache
native SaveGameCache takes gamecache whichCache returns boolean
native ReloadGameCachesFromDisk takes nothing returns boolean
native StoreInteger takes gamecache cache, string missionKey, string key, integer value returns nothing
native StoreReal takes gamecache cache, string missionKey, string key, real value returns nothing
native StoreBoolean takes gamecache cache, string missionKey, string key, boolean value returns nothing
native StoreString takes gamecache cache, string missionKey, string key, string value returns boolean
native SyncStoredInteger takes gamecache cache, string missionKey, string key returns nothing
native HaveStoredInteger takes gamecache cache, string missionKey, string key returns boolean
native HaveStoredString takes gamecache cache, string missionKey, string key returns boolean
native GetStoredInteger takes gamecache cache, string missionKey, string key returns integer
native GetStoredReal takes gamecache cache, string missionKey, string key returns real
native GetStoredBoolean takes gamecache cache, string missionKey, string key returns boolean
native GetStoredString takes gamecache cache, string missionKey, string key returns string
native FlushGameCache takes gamecache cache returns nothing
native FlushStoredMission takes gamecache cache, string missionKey returns nothing
native FlushStoredInteger takes gamecache cache, string missionKey, string key returns nothing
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

/// 存读闭环 + 缺键默认（语料注释实证「not found → 0」）+ 落盘臂
#[test]
fn store_load_roundtrip_and_defaults() {
    let it = load(
        "
globals
gamecache gc = null
integer i0 = -1
real r0 = -1.0
boolean b0 = true
string s0 = \"?\"
boolean saved = false
boolean reloaded = false
boolean saved_dangling = false
endglobals
function main takes nothing returns nothing
    set gc = InitGameCache(\"dota\")
    set saved = SaveGameCache(gc)
    set reloaded = ReloadGameCachesFromDisk()
    call StoreInteger(gc, \"creeps\", \"killed\", 42)
    call StoreReal(gc, \"creeps\", \"ratio\", 0.75)
    call StoreBoolean(gc, \"flags\", \"won\", true)
    call StoreString(gc, \"meta\", \"name\", \"DotA\")
    set i0 = GetStoredInteger(gc, \"creeps\", \"killed\")
    set r0 = GetStoredReal(gc, \"creeps\", \"ratio\")
    set b0 = GetStoredBoolean(gc, \"flags\", \"won\")
    set s0 = GetStoredString(gc, \"meta\", \"name\")
    set saved_dangling = SaveGameCache(null)
endfunction",
    );
    assert!(bool(&it, "saved"), "活缓存落盘答 true");
    assert!(bool(&it, "reloaded"), "Reload 恒 true（无磁盘，假设档）");
    assert_eq!(int(&it, "i0"), 42);
    assert_eq!(real(&it, "r0"), 0.75);
    assert!(bool(&it, "b0"));
    assert_eq!(string(&it, "s0"), "DotA");
    assert!(!bool(&it, "saved_dangling"), "null 缓存答 false");
}

/// 缺键默认 + 单槽型抹除 + 异型不隐转（int 存槽读 real 答 0.0）
#[test]
fn missing_and_type_erasure() {
    let it = load(
        "
globals
gamecache gc = null
integer miss_i = -1
real miss_r = -1.0
boolean miss_b = true
string miss_s = \"?\"
real erased = -1.0
integer after_str = -1
endglobals
function main takes nothing returns nothing
    set gc = InitGameCache(\"dota\")
    set miss_i = GetStoredInteger(gc, \"no\", \"key\")
    set miss_r = GetStoredReal(gc, \"no\", \"key\")
    set miss_b = GetStoredBoolean(gc, \"no\", \"key\")
    set miss_s = GetStoredString(gc, \"no\", \"key\")
    call StoreInteger(gc, \"m\", \"k\", 5)
    set erased = GetStoredReal(gc, \"m\", \"k\")
    call StoreString(gc, \"m\", \"k\", \"over\")
    set after_str = GetStoredInteger(gc, \"m\", \"k\")
endfunction",
    );
    assert_eq!(int(&it, "miss_i"), 0, "缺键答 0（语料注释实证）");
    assert_eq!(real(&it, "miss_r"), 0.0);
    assert!(!bool(&it, "miss_b"));
    assert_eq!(string(&it, "miss_s"), "");
    assert_eq!(real(&it, "erased"), 0.0, "int 槽读 real 不隐转");
    assert_eq!(int(&it, "after_str"), 0, "同键后存 String 抹掉 Int");
}

/// Sync no-op 退化（ADR-0009：值已在唯一缓存）+ Have 型盲
#[test]
fn sync_noop_and_have_type_blind() {
    let it = load(
        "
globals
gamecache gc = null
boolean have_i = false
boolean have_s_same_slot = false
integer v_after_sync = -1
boolean have_flushed = false
endglobals
function main takes nothing returns nothing
    set gc = InitGameCache(\"dota\")
    call StoreInteger(gc, \"m\", \"k\", 7)
    set have_i = HaveStoredInteger(gc, \"m\", \"k\")
    set have_s_same_slot = HaveStoredString(gc, \"m\", \"k\")
    call SyncStoredInteger(gc, \"m\", \"k\")
    set v_after_sync = GetStoredInteger(gc, \"m\", \"k\")
    call FlushStoredInteger(gc, \"m\", \"k\")
    set have_flushed = HaveStoredInteger(gc, \"m\", \"k\")
endfunction",
    );
    assert!(bool(&it, "have_i"));
    assert!(
        bool(&it, "have_s_same_slot"),
        "Have 型盲（同槽异型名也 true）"
    );
    assert_eq!(int(&it, "v_after_sync"), 7, "Sync no-op：值原样可读");
    assert!(!bool(&it, "have_flushed"), "typed flush 整槽移除（假设档）");
}

/// 三级冲洗：整表 / 按任务 / 按槽，任务隔离
#[test]
fn flush_levels() {
    let it = load(
        "
globals
gamecache gc = null
boolean m1_kept = false
boolean m2_gone = false
boolean m3_after_full = false
integer m1_v = -1
endglobals
function main takes nothing returns nothing
    set gc = InitGameCache(\"dota\")
    call StoreInteger(gc, \"m1\", \"a\", 1)
    call StoreInteger(gc, \"m1\", \"b\", 2)
    call StoreInteger(gc, \"m2\", \"a\", 3)
    call FlushStoredInteger(gc, \"m1\", \"a\")
    set m1_kept = HaveStoredInteger(gc, \"m1\", \"b\")
    set m1_v = GetStoredInteger(gc, \"m1\", \"a\")
    call FlushStoredMission(gc, \"m2\")
    set m2_gone = HaveStoredInteger(gc, \"m2\", \"a\")
    call FlushGameCache(gc)
    set m3_after_full = HaveStoredInteger(gc, \"m1\", \"b\")
endfunction",
    );
    assert!(bool(&it, "m1_kept"), "槽级冲洗不动同任务他键");
    assert_eq!(int(&it, "m1_v"), 0, "槽已冲洗");
    assert!(!bool(&it, "m2_gone"), "任务级冲洗清空该任务");
    assert!(!bool(&it, "m3_after_full"), "整表冲洗清全部");
}
