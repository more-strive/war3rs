//! quest 域测试：默认态/读写回路 / 条目独立生命周期 / 坏柄防御 / UI 空转。

use crate::{Interp, Value};

const NATIVES: &str = "
native CreateQuest takes nothing returns quest
native DestroyQuest takes quest q returns nothing
native QuestSetTitle takes quest q, string t returns nothing
native QuestSetDescription takes quest q, string d returns nothing
native QuestSetIconPath takes quest q, string p returns nothing
native QuestSetRequired takes quest q, boolean f returns nothing
native QuestSetCompleted takes quest q, boolean f returns nothing
native QuestSetDiscovered takes quest q, boolean f returns nothing
native QuestSetFailed takes quest q, boolean f returns nothing
native QuestSetEnabled takes quest q, boolean f returns nothing
native IsQuestRequired takes quest q returns boolean
native IsQuestCompleted takes quest q returns boolean
native IsQuestDiscovered takes quest q returns boolean
native IsQuestFailed takes quest q returns boolean
native IsQuestEnabled takes quest q returns boolean
native QuestCreateItem takes quest q returns questitem
native QuestItemSetDescription takes questitem i, string d returns nothing
native QuestItemSetCompleted takes questitem i, boolean f returns nothing
native IsQuestItemCompleted takes questitem i returns boolean
native FlashQuestDialogButton takes nothing returns nothing
native ForceQuestDialogUpdate takes nothing returns nothing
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

fn bool(it: &Interp<'_>, n: &str) -> bool {
    match it.global(n) {
        Some(Value::Bool(b)) => *b,
        o => panic!("{n} 应为布尔，实际 {o:?}"),
    }
}

#[test]
fn defaults_then_full_readback() {
    let it = load(
        "
globals
quest q = null
boolean dEn = false
boolean dReq = true
boolean dCmp = true
boolean dDsc = true
boolean dFail = true
boolean rReq = false
boolean rCmp = false
boolean rDsc = false
boolean rFail = false
boolean rEn = true
endglobals
function main takes nothing returns nothing
    set q = CreateQuest()
    set dEn = IsQuestEnabled(q)
    set dReq = IsQuestRequired(q)
    set dCmp = IsQuestCompleted(q)
    set dDsc = IsQuestDiscovered(q)
    set dFail = IsQuestFailed(q)
    call QuestSetTitle(q, \"主线\")
    call QuestSetDescription(q, \"守住世界树\")
    call QuestSetIconPath(q, \"ReplaceableTextures\\\\CommandButtons\\\\BTNQuest.blp\")
    call QuestSetRequired(q, true)
    call QuestSetCompleted(q, true)
    call QuestSetDiscovered(q, true)
    call QuestSetFailed(q, true)
    call QuestSetEnabled(q, false)
    set rReq = IsQuestRequired(q)
    set rCmp = IsQuestCompleted(q)
    set rDsc = IsQuestDiscovered(q)
    set rFail = IsQuestFailed(q)
    set rEn = IsQuestEnabled(q)
endfunction
    ",
    );
    // 默认态：仅 enabled=true（假设档，见模块注释）
    assert!(bool(&it, "dEn"));
    assert!(!bool(&it, "dReq") && !bool(&it, "dCmp"));
    assert!(!bool(&it, "dDsc") && !bool(&it, "dFail"));
    // 全置后逐项读回
    assert!(bool(&it, "rReq") && bool(&it, "rCmp"));
    assert!(bool(&it, "rDsc") && bool(&it, "rFail"));
    assert!(!bool(&it, "rEn"));
}

/// 条目独立生命周期：DestroyQuest 后条目照常读写（假设档语义锁——
/// 引擎若连坐销毁，此测试换断言即可）
#[test]
fn items_survive_quest_destruction() {
    let it = load(
        "
globals
quest q = null
questitem i1 = null
questitem i2 = null
boolean after1 = false
boolean after2 = false
boolean deadQuest = true
endglobals
function main takes nothing returns nothing
    set q = CreateQuest()
    set i1 = QuestCreateItem(q)
    set i2 = QuestCreateItem(q)
    call QuestItemSetCompleted(i1, true)
    call DestroyQuest(q)
    set after1 = IsQuestItemCompleted(i1)
    call QuestItemSetCompleted(i2, true)
    set after2 = IsQuestItemCompleted(i2)
    set deadQuest = IsQuestCompleted(q)
endfunction
    ",
    );
    assert!(bool(&it, "after1"), "条目不随板销毁（假设档）");
    assert!(bool(&it, "after2"), "销毁后条目仍可写读");
    assert!(!bool(&it, "deadQuest"), "坏柄 IsQuest 答 false");
}

#[test]
fn bad_handles_are_inert() {
    let it = load(
        "
globals
quest q = null
boolean b = true
endglobals
function main takes nothing returns nothing
    set q = CreateQuest()
    call DestroyQuest(q)
    call QuestSetTitle(q, \"无效\")
    call QuestSetCompleted(q, true)
    set b = IsQuestCompleted(q)
    call FlashQuestDialogButton()
    call ForceQuestDialogUpdate()
endfunction
    ",
    );
    assert!(!bool(&it, "b"), "坏柄 setter 空转、Is 答 false");
}

/// 记账态直断（env 域先例）：字符串三件无读回 native，内部表锁契约
#[test]
fn string_fields_bookkeeping() {
    let it = load(
        "
globals
quest q = null
endglobals
function main takes nothing returns nothing
    set q = CreateQuest()
    call QuestSetTitle(q, \"主线\")
    call QuestSetDescription(q, \"守住世界树\")
    call QuestSetIconPath(q, \"BTN.blp\")
endfunction
    ",
    );
    let q = it.quest.boards.values().next().expect("恰一块板");
    assert_eq!(q.title.as_ref(), "主线");
    assert_eq!(q.description.as_ref(), "守住世界树");
    assert_eq!(q.icon.as_ref(), "BTN.blp");
}
