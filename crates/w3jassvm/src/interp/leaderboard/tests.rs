//! leaderboard 域测试：生命周期/读回 / 玩家键 / 排序与下标 / 玩家绑定

use crate::{Interp, Value};

const NATIVES: &str = "
native Player takes integer number returns player
native CreateLeaderboard takes nothing returns leaderboard
native DestroyLeaderboard takes leaderboard lb returns nothing
native LeaderboardDisplay takes leaderboard lb, boolean show returns nothing
native IsLeaderboardDisplayed takes leaderboard lb returns boolean
native LeaderboardGetItemCount takes leaderboard lb returns integer
native LeaderboardSetSizeByItemCount takes leaderboard lb, integer count returns nothing
native LeaderboardAddItem takes leaderboard lb, string label, integer value, player p returns nothing
native LeaderboardRemoveItem takes leaderboard lb, integer index returns nothing
native LeaderboardRemovePlayerItem takes leaderboard lb, player p returns nothing
native LeaderboardClear takes leaderboard lb returns nothing
native LeaderboardSortItemsByValue takes leaderboard lb, boolean ascending returns nothing
native LeaderboardSortItemsByPlayer takes leaderboard lb, boolean ascending returns nothing
native LeaderboardSortItemsByLabel takes leaderboard lb, boolean ascending returns nothing
native LeaderboardHasPlayerItem takes leaderboard lb, player p returns boolean
native LeaderboardGetPlayerIndex takes leaderboard lb, player p returns integer
native LeaderboardSetLabel takes leaderboard lb, string label returns nothing
native LeaderboardGetLabelText takes leaderboard lb returns string
native PlayerSetLeaderboard takes player toPlayer, leaderboard lb returns nothing
native PlayerGetLeaderboard takes player toPlayer returns leaderboard
native LeaderboardSetItemValue takes leaderboard lb, integer whichItem, integer val returns nothing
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

/// 生命周期 + 读回：裸建不显示（BJ 包装实证）、计数、标题、清板、销毁后空转
#[test]
fn lifecycle_and_readback() {
    let it = load(
        "
globals
leaderboard lb = null
integer count0 = -1
integer count3 = -1
integer count_clear = -1
integer count_dead = -1
boolean shown0 = true
boolean shown1 = false
string label = \"?\"
endglobals
function main takes nothing returns nothing
    set lb = CreateLeaderboard()
    set count0 = LeaderboardGetItemCount(lb)
    set shown0 = IsLeaderboardDisplayed(lb)
    call LeaderboardSetLabel(lb, \"Kills\")
    set label = LeaderboardGetLabelText(lb)
    call LeaderboardDisplay(lb, true)
    set shown1 = IsLeaderboardDisplayed(lb)
    call LeaderboardAddItem(lb, \"a\", 1, Player(0))
    call LeaderboardAddItem(lb, \"b\", 2, Player(1))
    call LeaderboardAddItem(lb, \"c\", 3, Player(2))
    set count3 = LeaderboardGetItemCount(lb)
    call LeaderboardSetSizeByItemCount(lb, 3)
    call LeaderboardClear(lb)
    set count_clear = LeaderboardGetItemCount(lb)
    set label = LeaderboardGetLabelText(lb)
    call DestroyLeaderboard(lb)
    set count_dead = LeaderboardGetItemCount(lb)
endfunction",
    );
    assert_eq!(int(&it, "count0"), 0, "裸建零条目");
    assert!(
        !bool(&it, "shown0"),
        "裸建不显示（CreateLeaderboardBJ 显式 Display 实证）"
    );
    assert!(bool(&it, "shown1"));
    assert_eq!(string(&it, "label"), "Kills", "Clear 只清条目，标题保留");
    assert_eq!(int(&it, "count3"), 3);
    assert_eq!(int(&it, "count_clear"), 0);
    assert_eq!(int(&it, "count_dead"), 0, "销毁后读回空转（0）");
}

/// 玩家键读回：Has/GetIndex（0 基、无条目 -1）/ RemovePlayerItem 移位 /
/// 裸 AddItem 同玩家多条取首条（去重是 BJ 包装层职责）
#[test]
fn player_keyed_items() {
    let it = load(
        "
globals
leaderboard lb = null
boolean has1 = false
boolean has9 = false
integer idx1 = -99
integer idx2 = -99
integer idx_missing = -99
integer idx_after_remove = -99
integer dup_first = -99
endglobals
function main takes nothing returns nothing
    set lb = CreateLeaderboard()
    call LeaderboardAddItem(lb, \"a\", 10, Player(0))
    call LeaderboardAddItem(lb, \"b\", 20, Player(1))
    call LeaderboardAddItem(lb, \"c\", 30, Player(2))
    set has1 = LeaderboardHasPlayerItem(lb, Player(1))
    set has9 = LeaderboardHasPlayerItem(lb, Player(9))
    set idx1 = LeaderboardGetPlayerIndex(lb, Player(1))
    set idx2 = LeaderboardGetPlayerIndex(lb, Player(2))
    set idx_missing = LeaderboardGetPlayerIndex(lb, Player(9))
    call LeaderboardRemovePlayerItem(lb, Player(0))
    set idx_after_remove = LeaderboardGetPlayerIndex(lb, Player(2))
    call LeaderboardAddItem(lb, \"dup\", 40, Player(2))
    set dup_first = LeaderboardGetPlayerIndex(lb, Player(2))
endfunction",
    );
    assert!(bool(&it, "has1"));
    assert!(!bool(&it, "has9"));
    assert_eq!(int(&it, "idx1"), 1, "0 基下标");
    assert_eq!(int(&it, "idx2"), 2);
    assert_eq!(int(&it, "idx_missing"), -1, "无条目 -1（假设档）");
    assert_eq!(int(&it, "idx_after_remove"), 1, "玩家删后移位");
    assert_eq!(int(&it, "dup_first"), 1, "裸同玩家多条取首条");
}

/// 排序（稳定）+ 索引删/改：GetPlayerIndex 是条目序的唯一读回出口。
/// 插入序故意 ≠ 值序 ≠ 标签字典序（b/p1/20, a/p0/10, c/p2/30），三键各证
#[test]
fn sorting_and_index_ops() {
    let it = load(
        "
globals
leaderboard lb = null
integer desc_p2 = -99
integer desc_p0 = -99
integer asc_p2 = -99
integer tie_p0 = -99
integer tie_p1 = -99
integer after_idxrm = -99
integer label_sort_p1 = -99
integer player_sort_p2 = -99
endglobals
function main takes nothing returns nothing
    set lb = CreateLeaderboard()
    call LeaderboardAddItem(lb, \"b\", 20, Player(1))
    call LeaderboardAddItem(lb, \"a\", 10, Player(0))
    call LeaderboardAddItem(lb, \"c\", 30, Player(2))
    call LeaderboardSortItemsByValue(lb, false)
    set desc_p2 = LeaderboardGetPlayerIndex(lb, Player(2))
    set desc_p0 = LeaderboardGetPlayerIndex(lb, Player(0))
    call LeaderboardSortItemsByValue(lb, true)
    set asc_p2 = LeaderboardGetPlayerIndex(lb, Player(2))
    // 同值并列：稳定——a(插入在前) 保持在 b 前
    call LeaderboardSetItemValue(lb, 0, 99)
    call LeaderboardSetItemValue(lb, 1, 99)
    call LeaderboardSortItemsByValue(lb, false)
    set tie_p0 = LeaderboardGetPlayerIndex(lb, Player(0))
    set tie_p1 = LeaderboardGetPlayerIndex(lb, Player(1))
    // 索引删：此刻序 [a, b, c]，删 0 号后 c 从 2 移到 1
    call LeaderboardRemoveItem(lb, 0)
    set after_idxrm = LeaderboardGetPlayerIndex(lb, Player(2))
    // 剩 [b, c]：标签序 b<c 与当前同序，玩家序 p1<p2 同序——各自再证一遍
    call LeaderboardSortItemsByLabel(lb, true)
    set label_sort_p1 = LeaderboardGetPlayerIndex(lb, Player(1))
    call LeaderboardSortItemsByPlayer(lb, true)
    set player_sort_p2 = LeaderboardGetPlayerIndex(lb, Player(2))
endfunction",
    );
    assert_eq!(int(&it, "desc_p2"), 0, "值降序：c(30) 居首");
    assert_eq!(int(&it, "desc_p0"), 2, "值降序：a(10) 垫底");
    assert_eq!(int(&it, "asc_p2"), 2, "值升序：c 垫底");
    assert_eq!(int(&it, "tie_p0"), 0, "同值稳定：a 保持在前");
    assert_eq!(int(&it, "tie_p1"), 1);
    assert_eq!(int(&it, "after_idxrm"), 1, "索引删 0 号后 c 前移 2→1");
    assert_eq!(int(&it, "label_sort_p1"), 0, "标签序 b<c：p1 居首");
    assert_eq!(int(&it, "player_sort_p2"), 1, "玩家序（槽位序）p2 居次");
}

/// 玩家绑定：Set/Get、null 解绑、销毁连坐解绑
#[test]
fn player_board_binding() {
    let it = load(
        "
globals
leaderboard lb = null
leaderboard got = null
boolean bound = false
boolean unbound = false
boolean freed_on_destroy = false
endglobals
function main takes nothing returns nothing
    set lb = CreateLeaderboard()
    call PlayerSetLeaderboard(Player(3), lb)
    set bound = PlayerGetLeaderboard(Player(3)) == lb
    call PlayerSetLeaderboard(Player(3), null)
    set unbound = PlayerGetLeaderboard(Player(3)) == null
    call PlayerSetLeaderboard(Player(4), lb)
    call DestroyLeaderboard(lb)
    set freed_on_destroy = PlayerGetLeaderboard(Player(4)) == null
endfunction",
    );
    assert!(bool(&it, "bound"));
    assert!(bool(&it, "unbound"), "绑 null = 解绑（假设档）");
    assert!(bool(&it, "freed_on_destroy"), "销毁连坐解绑（假设档）");
}

/// 大整数条目值可分辨（第三十二刀批量修回归锁）：相邻大值 16777216 与
/// 16777217 降序后必须 p1 居首——坏写法把 16777217 吞成 16777216 → 并列
/// → 稳定序保 p0 在前 → 此锁即红
#[test]
fn large_value_sort_discriminates() {
    let it = load(
        "
globals
leaderboard lb = null
integer idx_p1 = -99
endglobals
function main takes nothing returns nothing
    set lb = CreateLeaderboard()
    call LeaderboardAddItem(lb, \"a\", 16777216, Player(0))
    call LeaderboardAddItem(lb, \"b\", 16777217, Player(1))
    call LeaderboardSortItemsByValue(lb, false)
    set idx_p1 = LeaderboardGetPlayerIndex(lb, Player(1))
endfunction",
    );
    assert_eq!(int(&it, "idx_p1"), 0, "16777217 > 16777216：p1 居首");
}
