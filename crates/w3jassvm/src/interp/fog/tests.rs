//! 雾域测试：modifier 生命周期 / Start-Stop 播放位 / memo 同柄 /
//! IsUnitFogged 假设档 / SetTerrainFogEx 记账

use crate::Interp;

const NATIVES: &str = "
constant native ConvertFogState takes integer i returns fogstate
native CreateFogModifierRadius takes player forWhichPlayer, fogstate whichState, real centerx, real centerY, real radius, boolean useSharedVision, boolean afterUnits returns fogmodifier
native DestroyFogModifier takes fogmodifier whichFogModifier returns nothing
native FogModifierStart takes fogmodifier whichFogModifier returns nothing
native FogModifierStop takes fogmodifier whichFogModifier returns nothing
constant native IsUnitFogged takes unit whichUnit, player whichPlayer returns boolean
native SetTerrainFogEx takes integer style, real zstart, real zend, real density, real red, real green, real blue returns nothing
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

#[test]
fn fog_modifier_lifecycle_and_flags() {
    let mut it = load(
        "
globals
    fogstate VIS = ConvertFogState(4)
    fogmodifier m1
    fogmodifier m2
    boolean fogged
endglobals
function main takes nothing returns nothing
endfunction
function probe takes nothing returns nothing
    set m1 = CreateFogModifierRadius(Player(0), VIS, 100.0, 200.0, 800.0, true, false)
    call FogModifierStart(m1)
    set m2 = CreateFogModifierRadius(Player(1), VIS, 0.0, 0.0, 400.0, false, false)
    call FogModifierStop(m1)
    call DestroyFogModifier(m2)
    set fogged = IsUnitFogged(null, Player(0))
endfunction",
    );
    it.call("probe").expect("probe");
    assert_eq!(it.fog.mods.len(), 1, "Destroy 后只剩一个修改器");
    assert_eq!(it.fog.mods[0].state, 4, "fogstate 码记账");
    assert!(!it.fog.mods[0].started, "Start 后 Stop 应置回");
    assert!(
        matches!(it.global("fogged"), Some(crate::Value::Bool(false))),
        "IsUnitFogged 假设档 false"
    );
}

#[test]
fn fog_state_memo_and_terrain_fog_bookkeeping() {
    let mut it = load(
        "
globals
    fogstate A = ConvertFogState(2)
    fogstate B = ConvertFogState(2)
    boolean same
endglobals
function main takes nothing returns nothing
endfunction
function probe takes nothing returns nothing
    set same = (A == B)
    call SetTerrainFogEx(0, 100.0, 500.0, 0.5, 0.1, 0.2, 0.3)
endfunction",
    );
    it.call("probe").expect("probe");
    assert!(matches!(it.global("same"), Some(crate::Value::Bool(true))));
    assert_eq!(it.fog.terrain_fog, [100.0, 500.0, 0.5, 0.1, 0.2, 0.3]);
}
