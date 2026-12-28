//! E-0311 75 native JASS 桥：名册互证、统一 null 句柄门、已销毁句柄门、串域边界与
//! 75 名正向全覆盖收口（三族流程见 `bridge_flows`）。
//!
//! 名单＝静态摘要 §7 归档表（75 行，机械解析）；每个 native 都经 `TickExecCore::try_call`
//! 打到桥上并以 `quest_board()` 读面核对效果。

#![allow(dead_code)]

use std::collections::BTreeSet;

use super::harness::*;
use super::probe::*;
use war3::jass::slot_kind;
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::{sig_argc, TickExecCore, PLAYER_HANDLE_BASE};
use war3::world_runtime::quest_board::{resolve_trigstr, trigstr_index, QuestBoardState};

/// 字面量串表（下标＝JASS 串 id）。
pub(super) const STRS: &[&str] = &[
    "",
    "beta",
    "Alpha",
    "TRIGSTR_7",
    "DEF_VAL",
    "ICON11",
    "title",
    "任务七",
    "DEF_ICON",
    "R0C0",
    "alpha",
    "Beta",
];
pub(super) const S_EMPTY: usize = 0;
pub(super) const S_BETA: usize = 1;
pub(super) const S_ALPHA: usize = 2;
pub(super) const S_TRIG: usize = 3;
pub(super) const S_DEF_VAL: usize = 4;
pub(super) const S_ICON11: usize = 5;
pub(super) const S_TITLE: usize = 6;
pub(super) const S_WTS7: usize = 7;
pub(super) const S_DEF_ICON: usize = 8;
pub(super) const S_R0C0: usize = 9;
pub(super) const S_ALPHA_LOWER: usize = 10;
pub(super) const S_BETA_CAP: usize = 11;

pub(super) fn core() -> TickExecCore {
    let mut c = TickExecCore::new();
    c.set_literal_strings(&STRS.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    c.map_host_mut().local_slot = Some(1);
    c
}

pub(super) fn s(id: usize) -> Slot {
    Slot {
        kind: slot_kind::STRING,
        value: id as i32,
    }
}
pub(super) fn i(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}
pub(super) fn b(v: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: v as i32,
    }
}
pub(super) fn r(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}
pub(super) fn nul() -> Slot {
    Slot { kind: 0, value: 0 }
}
/// 玩家句柄（`PLAYER_HANDLE_BASE+slot`，桥侧产品句柄域）。
pub(super) fn pl(slot: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: PLAYER_HANDLE_BASE.wrapping_add(slot),
    }
}

pub(super) struct Ctx {
    pub core: TickExecCore,
    pub touched: BTreeSet<String>,
}

impl Ctx {
    pub fn call(&mut self, name: &str, args: &[Slot]) -> Slot {
        self.touched.insert(name.to_string());
        self.core
            .try_call(name, args)
            .unwrap_or_else(|e| panic!("{name} 结构化拒：{}", e.what))
    }
    pub fn qb(&self) -> &QuestBoardState {
        self.core.quest_board()
    }
}

pub(super) fn ctx() -> Ctx {
    Ctx {
        core: core(),
        touched: BTreeSet::new(),
    }
}

/// 静态摘要 §7 归档表 × 注册表互证（名／签名／fn VA 三者逐行一致；75 行；分类计数）。
pub(super) fn static_rows_check(ev: &Evidence) -> Vec<NativeRow> {
    let rows = native_rows(&ev.summary_static);
    assert_eq!(rows.len(), 75, "§7 须 75 行");
    let names: BTreeSet<&str> = rows.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names.len(), 75, "§7 名唯一");
    for row in &rows {
        let e = war3::jass::native(&row.name).unwrap_or_else(|| panic!("注册表缺 {}", row.name));
        assert_eq!(e.fn_va, row.va, "{} fn VA", row.name);
        assert_eq!(e.sig, row.sig, "{} 签名", row.name);
    }
    let tally = ev
        .summary_static
        .lines()
        .find(|l| l.contains("归档汇总: total="))
        .expect("静态摘要缺归档汇总行");
    assert_eq!(
        &all_nums(tally)[..4],
        &[75, 31, 41, 3],
        "归档汇总 total/DATA_PURE/DATA_UI/UI_ONLY"
    );
    let count = |class: &str| rows.iter().filter(|r| r.class == class).count();
    assert_eq!(
        (count("DATA_PURE"), count("DATA_UI"), count("UI_ONLY")),
        (31, 41, 3)
    );
    rows
}

#[test]
fn static_summary_75_natives_match_registry() {
    let ev = evidence();
    let rows = static_rows_check(ev);
    // 三族行数：Quest 21／Leaderboard 27／Multiboard 27（含 PlayerGet/SetLeaderboard 两名归 Leaderboard 族）。
    let quest = |k: &str| rows.iter().filter(|r| r.name.contains(k)).count();
    assert_eq!(
        (quest("Quest"), quest("Leaderboard"), quest("Multiboard")),
        (21, 27, 27)
    );
    // 静态摘要 §2 vtable／§3 vt+0x5c 表 × 产品类身份锚。
    for (cls, got) in [
        (
            "CQuest",
            war3::world_runtime::quest_board::quest::Quest::ENGINE_VTABLE,
        ),
        (
            "CQuestItem",
            war3::world_runtime::quest_board::quest::QuestItem::ENGINE_VTABLE,
        ),
        (
            "CQuestManager",
            war3::world_runtime::quest_board::quest::QuestStore::ENGINE_VTABLE,
        ),
        (
            "CLeaderboardWar3",
            war3::world_runtime::quest_board::leaderboard::Leaderboard::ENGINE_VTABLE,
        ),
        (
            "CMultiboardWar3",
            war3::world_runtime::quest_board::multiboard::Multiboard::ENGINE_VTABLE,
        ),
        (
            "CMultiboardItemWar3",
            war3::world_runtime::quest_board::multiboard::MultiboardItem::ENGINE_VTABLE,
        ),
        (
            "CLeaderboard",
            war3::world_runtime::quest_board::leaderboard::LeaderboardFrame::ENGINE_VTABLE,
        ),
        (
            "CMultiboard",
            war3::world_runtime::quest_board::multiboard::MultiboardFrame::ENGINE_VTABLE,
        ),
    ] {
        let line = ev
            .summary_static
            .lines()
            .find(|l| l.starts_with(&format!("  {cls} ")) || l.starts_with(&format!("  {cls} vt=")))
            .unwrap_or_else(|| panic!("静态摘要 §2 缺 {cls} 行"));
        assert_eq!(num_after(line, "vt=") as u32, got, "{cls} vtable");
    }
    for (cls, got) in [
        (
            "CQuest",
            war3::world_runtime::quest_board::quest::Quest::ENGINE_VT_SLOT_5C,
        ),
        (
            "CQuestItem",
            war3::world_runtime::quest_board::quest::QuestItem::ENGINE_VT_SLOT_5C,
        ),
        (
            "CQuestManager",
            war3::world_runtime::quest_board::quest::QuestStore::ENGINE_VT_SLOT_5C,
        ),
        (
            "CLeaderboardWar3",
            war3::world_runtime::quest_board::leaderboard::Leaderboard::ENGINE_VT_SLOT_5C,
        ),
        (
            "CMultiboardWar3",
            war3::world_runtime::quest_board::multiboard::Multiboard::ENGINE_VT_SLOT_5C,
        ),
        (
            "CMultiboardItemWar3",
            war3::world_runtime::quest_board::multiboard::MultiboardItem::ENGINE_VT_SLOT_5C,
        ),
    ] {
        // §3 段内取行（§2 有同名行）。
        let sec3 = {
            let a = ev.summary_static.find("## 3. ").expect("静态摘要缺 §3");
            let b = ev.summary_static[a..]
                .find("## 4. ")
                .expect("静态摘要缺 §4")
                + a;
            &ev.summary_static[a..b]
        };
        let line = sec3
            .lines()
            .find(|l| l.starts_with(&format!("  {cls} ")))
            .unwrap_or_else(|| panic!("静态摘要 §3 缺 {cls} 行"));
        assert_eq!(num_after(line, "vt+0x5c=") as u32, got, "{cls} vt+0x5c");
    }
}

/// 统一 null 句柄门（E-0311 Q4：void 静默、bool/int/handle/string 返 0、唯
/// `LeaderboardGetPlayerIndex` 返 -1；带句柄实参者零状态变更）。
#[test]
fn null_gate_uniform_across_75() {
    let ev = evidence();
    let rows = static_rows_check(ev);
    let mut c = core();
    let mut handle_taking = 0usize;
    for row in &rows {
        let e = war3::jass::native(&row.name).unwrap();
        let args: Vec<Slot> = (0..sig_argc(e.sig)).map(|_| nul()).collect();
        // 句柄实参＝参数表含 `H`（返回型 `H*` 不算）。
        let params = &e.sig[1..e.sig.find(')').unwrap()];
        let takes_handle = params.contains('H');
        let before = format!("{:?}", c.quest_board());
        let out = c.try_call(&row.name, &args).unwrap_or_else(|err| {
            panic!("{} null 门须安全早退，实结构化拒：{}", row.name, err.what)
        });
        // 无句柄实参的 6 名（CreateQuest/CreateLeaderboard/CreateMultiboard 与三个
        // UI_ONLY）空参即合法调用——只要求 Ok；带句柄实参者才适用 null 门。
        let want = if row.name == "LeaderboardGetPlayerIndex" {
            -1
        } else {
            0
        };
        if takes_handle {
            handle_taking += 1;
            assert_eq!(out.value, want, "{} null 门返回值", row.name);
            assert_eq!(
                out.kind == 0,
                e.sig.ends_with(")V"),
                "{} 返回槽型",
                row.name
            );
            assert_eq!(
                before,
                format!("{:?}", c.quest_board()),
                "{} null 句柄零状态变更",
                row.name
            );
        }
    }
    assert_eq!(handle_taking, 69, "75 名中带句柄实参者");
}

/// 已销毁句柄门：DestroyLeaderboard／DestroyMultiboard／ReleaseItem 之后的句柄一律早退
/// 且零变更；`DestroyQuest` 不标自身失效（原版边界）而其子项失效。
#[test]
fn destroyed_handles_gate_silently() {
    let mut x = ctx();
    let q = x.call("CreateQuest", &[]);
    let qi = x.call("QuestCreateItem", &[q]);
    x.call("DestroyQuest", &[q]);
    let lb = x.call("CreateLeaderboard", &[]);
    x.call("DestroyLeaderboard", &[lb]);
    let mb = x.call("CreateMultiboard", &[]);
    x.call("MultiboardSetRowCount", &[mb, i(1)]);
    x.call("MultiboardSetColumnCount", &[mb, i(1)]);
    let it = x.call("MultiboardGetItem", &[mb, i(0), i(0)]);
    x.call("MultiboardReleaseItem", &[it]);
    x.call("DestroyMultiboard", &[mb]);
    let dead: [(&str, Vec<Slot>); 13] = [
        ("QuestItemSetCompleted", vec![qi, i(1)]),
        ("IsQuestItemCompleted", vec![qi]),
        ("QuestItemSetDescription", vec![qi, s(S_BETA)]),
        ("IsLeaderboardDisplayed", vec![lb]),
        ("LeaderboardGetItemCount", vec![lb]),
        ("LeaderboardSetLabel", vec![lb, s(S_TITLE)]),
        ("LeaderboardDisplay", vec![lb, i(1)]),
        ("PlayerSetLeaderboard", vec![pl(1), lb]),
        ("MultiboardGetRowCount", vec![mb]),
        ("MultiboardDisplay", vec![mb, i(1)]),
        ("MultiboardSetItemValue", vec![it, s(S_BETA)]),
        ("MultiboardSetItemWidth", vec![it, r(0.5)]),
        ("MultiboardReleaseItem", vec![it]),
    ];
    for (name, args) in dead {
        let before = format!("{:?}", x.core.quest_board());
        let out = x
            .core
            .try_call(name, &args)
            .unwrap_or_else(|e| panic!("{name} 已销毁句柄须静默，实结构化拒：{}", e.what));
        assert_eq!(out.value, 0, "{name}");
        assert_eq!(
            before,
            format!("{:?}", x.core.quest_board()),
            "{name} 已销毁句柄零状态变更"
        );
    }
    // 原版边界：CQuest::vt+0x5c 不调基类——Hquest 仍可读写。
    assert_eq!(x.call("IsQuestCompleted", &[q]).value, 0);
    x.call("QuestSetCompleted", &[q, i(1)]);
    assert_eq!(x.call("IsQuestCompleted", &[q]).value, 1);
}

/// TRIGSTR 解析链（E-0211 增补V 未决①收口：`FUN_6f1fba20`→`FUN_6f6d0fa0` 前缀比＋
/// `atoi` 后缀→`FUN_6f6d0ca0` 表查，miss→`DAT_6f950d90` 空串；非 TRIGSTR→原 cstr）。
#[test]
fn trigstr_resolver_follows_e0211v_chain() {
    let wts = |idx: i32| match idx {
        7 => Some("任务七".to_string()),
        0 => Some("零".to_string()),
        _ => None,
    };
    assert_eq!(resolve_trigstr("", &wts), "", "cstr 空→0（null RCString）");
    assert_eq!(
        resolve_trigstr("plain", &wts),
        "plain",
        "非 TRIGSTR→原 cstr"
    );
    assert_eq!(resolve_trigstr("TRIGSTR_7", &wts), "任务七", "表查命中");
    assert_eq!(
        resolve_trigstr("TRIGSTR_8", &wts),
        "",
        "表查 miss→DAT_6f950d90 空串"
    );
    assert_eq!(
        resolve_trigstr("trigstr_7", &wts),
        "trigstr_7",
        "Ordinal_508 前缀比大小写敏感"
    );
    assert_eq!(
        resolve_trigstr("XTRIGSTR_7", &wts),
        "XTRIGSTR_7",
        "前缀比自首字节起"
    );
    assert_eq!(resolve_trigstr("TRIGSTR_", &wts), "零", "atoi(\"\")=0");
    assert_eq!(
        resolve_trigstr("TRIGSTR_12abc", &wts),
        "",
        "atoi 截断至非数字"
    );
    assert_eq!(resolve_trigstr("TRIGSTR_ 9", &wts), "", "atoi 跳前导空白");
    assert_eq!(resolve_trigstr("TRIGSTR_", &|_| None), "", "空表 miss");
    assert_eq!(trigstr_index("TRIGSTR_7"), Some(7));
    assert_eq!(trigstr_index("TRIGSTR_"), Some(0));
    assert_eq!(trigstr_index("TRIGSTR_-3"), Some(-3));
    assert_eq!(trigstr_index("plain"), None);
    assert_eq!(trigstr_index(""), None);
}

/// 串域边界：运行期串 id 不达桥→结构化拒；返回串仅能回字面量同内容 id，否则结构化拒；
/// null 串＝空串。
#[test]
fn string_domain_boundaries() {
    let mut x = ctx();
    let q = x.call("CreateQuest", &[]);
    let err = x
        .core
        .try_call("QuestSetTitle", &[q, s(STRS.len() + 5)])
        .unwrap_err();
    assert!(err.what.contains("串"), "运行期串拒因：{}", err.what);
    assert_eq!(err.anchor, 0x6f1f_26a0, "拒因锚＝native fn VA");
    x.call("QuestSetTitle", &[q, nul()]);
    assert_eq!(x.qb().quests.quest(1).unwrap().title, "", "null 串→空串");

    let mb = x.call("CreateMultiboard", &[]);
    x.core.set_wts_entry(7, "不在字面量表的文本");
    x.call("MultiboardSetTitleText", &[mb, s(S_TRIG)]);
    assert_eq!(
        x.qb().multiboards.get(1).unwrap().title,
        "不在字面量表的文本"
    );
    let out = x
        .core
        .try_call("MultiboardGetTitleText", &[mb])
        .expect("运行期串可达桥（E-0211 增补R：未命中字面量表入 core 串堆）");
    assert_eq!(out.kind, slot_kind::STRING);
    assert!(
        out.value >= war3::script_runtime::stream_vm::RUNTIME_STRING_BASE,
        "运行期串 id 应落运行期堆（得 {:#x}）",
        out.value
    );
    assert_eq!(
        x.core.strings.get(out.value),
        Some("不在字面量表的文本"),
        "运行期串堆内容回读"
    );
    x.call("MultiboardSetTitleText", &[mb, s(S_TITLE)]);
    let out = x.call("MultiboardGetTitleText", &[mb]);
    assert_eq!(
        (out.kind, out.value),
        (slot_kind::STRING, S_TITLE as i32),
        "同内容字面量→其 id"
    );
}

/// 75 native 正向全覆盖：收口＝打到桥上的名集等于静态摘要 §7 的 75 行名集。
#[test]
fn bridge_all_75_natives_positive() {
    let ev = evidence();
    let rows = static_rows_check(ev);
    let mut x = ctx();
    x.core.set_wts_entry(7, "任务七");
    super::bridge_flows::quest_flow(&mut x);
    super::bridge_flows::leaderboard_flow(&mut x);
    super::bridge_flows::multiboard_flow(&mut x);
    let want: BTreeSet<String> = rows.iter().map(|r| r.name.clone()).collect();
    let missing: Vec<&String> = want.difference(&x.touched).collect();
    let extra: Vec<&String> = x.touched.difference(&want).collect();
    assert!(
        missing.is_empty() && extra.is_empty(),
        "桥覆盖名集 ≠ §7 名集；未打到={missing:?} 多出={extra:?}"
    );
    eprintln!("E0311 桥：75/75 native 正向打到并核对");
}
