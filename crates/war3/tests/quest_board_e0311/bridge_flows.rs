//! E-0311 75 native JASS 桥三族正向流程（`bridge::bridge_all_75_natives_positive` 的
//! quest／leaderboard／multiboard 三段；共用调用登记集，收口＝名集等于 §7 的 75 行）。

#![allow(dead_code)]

use std::collections::BTreeMap;

use super::bridge::*;
use super::harness::Py;
use war3::jass::slot_kind;
use war3::script_runtime::quest_board_natives::{
    LEADERBOARD_HANDLE_BASE, MULTIBOARD_HANDLE_BASE, QUEST_HANDLE_BASE, QUEST_ITEM_HANDLE_BASE,
};
use war3::script_runtime::stream_vm::NativeBridge;

pub fn quest_flow(x: &mut Ctx) {
    let q = x.call("CreateQuest", &[]);
    assert_eq!(q.kind, slot_kind::HANDLE);
    let qid = (q.value.wrapping_sub(QUEST_HANDLE_BASE)) as u32;
    assert_eq!(qid, 1, "首枚任务 id=1");
    assert_eq!(
        x.qb().quests.quest(qid).unwrap().flags,
        0x16,
        "CreateQuest 初值 flags"
    );
    assert_eq!(x.qb().quests.order(), &[qid], "尾插");
    assert!(x.qb().hud.quest_button_enabled, "EnableQuestBtn(1)");
    assert!(x.qb().hud.quest_log_flag_3c4, "[gs+0x3c4]=1");
    let qi = x.call("QuestCreateItem", &[q]);
    assert_eq!(qi.kind, slot_kind::HANDLE);
    let qiid = (qi.value.wrapping_sub(QUEST_ITEM_HANDLE_BASE)) as u32;
    assert_eq!(
        x.qb().quests.quest(qid).unwrap().items,
        vec![qiid],
        "子项尾插"
    );
    assert_eq!(
        x.qb().quests.item(qiid).unwrap().flags,
        0,
        "CQuestItem flags=0"
    );
    assert_eq!(x.call("QuestCreateItem", &[nul()]).value, 0, "null→0");
    let flags_table = [
        ("QuestSetCompleted", "IsQuestCompleted", 0x01u32),
        ("QuestSetRequired", "IsQuestRequired", 0x02),
        ("QuestSetDiscovered", "IsQuestDiscovered", 0x04),
        ("QuestSetFailed", "IsQuestFailed", 0x08),
        ("QuestSetEnabled", "IsQuestEnabled", 0x10),
    ];
    for (set, is_, bit) in flags_table {
        // CreateQuest 初值 0x16＝required|discovered|enabled（completed/failed 位为 0）。
        assert_eq!(
            x.call(is_, &[q]).value,
            ((0x16 & bit) != 0) as i32,
            "{is_} 初值（0x16 含该位）"
        );
        x.call(set, &[q, b(false)]);
        assert_eq!(x.call(is_, &[q]).value, 0, "{is_} 清位后");
        x.call(set, &[q, b(true)]);
        assert_eq!(x.call(is_, &[q]).value, 1, "{is_} 置位后");
    }
    assert_eq!(x.qb().quests.quest(qid).unwrap().flags, 0x1f);
    assert_eq!(x.call("QuestItemSetCompleted", &[qi, b(true)]).kind, 0);
    assert_eq!(x.call("IsQuestItemCompleted", &[qi]).value, 1);
    // 串：TRIGSTR 展开（title／description／itemDesc）vs 原串（iconPath）。
    x.call("QuestSetTitle", &[q, s(S_TRIG)]);
    assert_eq!(
        x.qb().quests.quest(qid).unwrap().title,
        "任务七",
        "QuestSetTitle 经 TRIGSTR 展开"
    );
    x.call("QuestSetDescription", &[q, s(S_DEF_VAL)]);
    assert_eq!(x.qb().quests.quest(qid).unwrap().description, "DEF_VAL");
    x.call("QuestSetIconPath", &[q, s(S_TRIG)]);
    assert_eq!(
        x.qb().quests.quest(qid).unwrap().icon_path,
        "TRIGSTR_7",
        "QuestSetIconPath 保留原串"
    );
    x.call("QuestItemSetDescription", &[qi, s(S_BETA)]);
    assert_eq!(x.qb().quests.item(qiid).unwrap().description, "beta");
    x.call("DestroyQuest", &[q]);
    assert!(x.qb().quests.order().is_empty(), "摘链");
    assert_eq!(
        x.call("IsQuestCompleted", &[q]).value,
        1,
        "原版边界：自身未标失效"
    );
    x.call("QuestSetCompleted", &[q, b(false)]);
    assert_eq!(x.call("IsQuestCompleted", &[q]).value, 0, "摘链后仍可写");
    assert_eq!(x.call("IsQuestItemCompleted", &[qi]).value, 0, "子项已销毁");
    // UI_ONLY：Flash／ForceUpdate。
    assert!(!x.qb().hud.quest_dialog_dirty && x.qb().hud.quest_dialog_rebuilds == 0);
    x.call("FlashQuestDialogButton", &[]);
    assert_eq!(x.qb().hud.flash_btn_calls, 1);
    assert_eq!(x.qb().hud.quest_log_modified_plays, 1);
    assert!(x.qb().hud.quest_button_flashing, "任务框未打开→闪烁");
    assert!(
        x.qb().hud.quest_dialog_dirty,
        "ForceUpdate 遇任务框关闭→挂起重build"
    );
    assert_eq!(x.qb().hud.force_update_calls, 1);
    x.call("ForceQuestDialogUpdate", &[]);
    assert_eq!(x.qb().hud.force_update_calls, 2);
    assert_eq!(x.qb().hud.quest_dialog_rebuilds, 0);
    x.core.quest_board_mut().hud.quest_dialog_open = true;
    x.call("FlashQuestDialogButton", &[]);
    assert_eq!(x.qb().hud.flash_btn_calls, 2);
    assert_eq!(x.qb().hud.quest_log_modified_plays, 2);
    assert!(
        x.qb().hud.quest_button_flashing,
        "任务框已打开→不启动闪烁（旗不变）"
    );
    assert!(
        !x.qb().hud.quest_dialog_dirty,
        "任务框已打开→即时重建，脏清"
    );
    x.call("ForceQuestDialogUpdate", &[]);
    // 四次 ForceUpdate：Flash①／Force①／Flash②（开框，即时重建）／Force②。
    assert_eq!(x.qb().hud.quest_dialog_rebuilds, 2);
    assert_eq!(x.qb().hud.force_update_calls, 4);
}

pub fn leaderboard_flow(x: &mut Ctx) {
    // 队色供给面（FUN_6f3266a0 读取体未入档——槽 1 故意不供给以验结构化拒）。
    let colors: BTreeMap<i32, u32> = [
        (0, 0xFF11_1111u32),
        (2, 0xFF33_3333),
        (3, 0xFF44_4444),
        (4, 0xFF55_5555),
    ]
    .into_iter()
    .collect();
    for (slot, color) in &colors {
        x.core.set_player_team_color(*slot, *color);
    }
    let lb = x.call("CreateLeaderboard", &[]);
    assert_eq!(lb.kind, slot_kind::HANDLE);
    let lbid = (lb.value.wrapping_sub(LEADERBOARD_HANDLE_BASE)) as u32;
    assert_eq!(lbid, 1);
    x.call("LeaderboardAddItem", &[lb, s(S_BETA), i(30), nul()]);
    assert_eq!(
        x.call("LeaderboardGetItemCount", &[lb]).value,
        0,
        "null 玩家→静默"
    );
    let err = x
        .core
        .try_call("LeaderboardAddItem", &[lb, s(S_BETA), i(30), pl(1)])
        .unwrap_err();
    assert!(
        err.what.contains("队色"),
        "队色未供给须结构化拒：{}",
        err.what
    );
    assert_eq!(err.anchor, 0x6f1e_fcf0);
    let items = |x: &Ctx| x.qb().leaderboards.frame(lbid).unwrap().items.clone();
    x.call("LeaderboardAddItem", &[lb, s(S_BETA), i(30), pl(2)]);
    {
        let it = &items(x)[0];
        assert_eq!(
            (it.label.as_str(), it.value, it.player_slot),
            ("beta", 30, 2)
        );
        assert_eq!(
            (it.show_label, it.show_value, it.show_icon),
            (true, true, false),
            "show_icon 强制初值 false"
        );
        assert_eq!(
            (it.label_color, it.value_color),
            (0xFF33_3333, 0xFF33_3333),
            "默认取玩家队色"
        );
    }
    x.call("LeaderboardAddItem", &[lb, s(S_ALPHA), i(-5), pl(0)]);
    x.call("LeaderboardAddItem", &[lb, s(S_ALPHA_LOWER), i(100), pl(3)]);
    x.call("LeaderboardAddItem", &[lb, s(S_BETA_CAP), i(10), pl(4)]);
    assert_eq!(x.call("LeaderboardGetItemCount", &[lb]).value, 4);
    assert_eq!(x.call("LeaderboardGetPlayerIndex", &[lb, pl(3)]).value, 2);
    assert_eq!(
        x.call("LeaderboardGetPlayerIndex", &[lb, pl(9)]).value,
        -1,
        "未命中→-1"
    );
    assert_eq!(
        x.call("LeaderboardGetPlayerIndex", &[nul(), pl(3)]).value,
        -1,
        "null→-1"
    );
    assert_eq!(x.call("LeaderboardHasPlayerItem", &[lb, pl(0)]).value, 1);
    assert_eq!(x.call("LeaderboardHasPlayerItem", &[lb, pl(9)]).value, 0);
    // 条目写（0-based 下标 0）。
    x.call("LeaderboardSetItemLabel", &[lb, i(0), s(S_TRIG)]);
    assert_eq!(
        items(x)[0].label,
        "任务七",
        "LeaderboardSetItemLabel 经 TRIGSTR 展开"
    );
    x.call("LeaderboardSetItemValue", &[lb, i(0), i(77)]);
    assert_eq!(items(x)[0].value, 77);
    x.call(
        "LeaderboardSetItemStyle",
        &[lb, i(0), b(false), b(false), b(true)],
    );
    assert_eq!(
        (
            items(x)[0].show_label,
            items(x)[0].show_value,
            items(x)[0].show_icon
        ),
        (false, false, true)
    );
    x.call(
        "LeaderboardSetItemLabelColor",
        &[lb, i(0), i(0x112), i(-1), i(0x34), i(0x80)],
    );
    assert_eq!(items(x)[0].label_color, 0x8012_FF34, "低 8 位截断无夹紧");
    x.call(
        "LeaderboardSetItemValueColor",
        &[lb, i(0), i(0xAA), i(0xBB), i(0xCC), i(0xDD)],
    );
    assert_eq!(items(x)[0].value_color, 0xDDAA_BBCC);
    let before = items(x);
    x.call("LeaderboardSetItemValue", &[lb, i(99), i(1)]);
    x.call(
        "LeaderboardSetItemStyle",
        &[lb, i(-1), b(true), b(true), b(true)],
    );
    assert_eq!(items(x), before, "下标越界静默");
    // 板级写：缺省＋全量覆写。
    x.call("LeaderboardSetLabel", &[lb, s(S_TITLE)]);
    assert_eq!(x.qb().leaderboards.get(lbid).unwrap().label, "title");
    assert!(
        x.qb().leaderboards.frame(lbid).unwrap().title_shown,
        "非空串→ShowTitle(1)"
    );
    assert_eq!(
        x.call("LeaderboardGetLabelText", &[lb]).value,
        S_TITLE as i32
    );
    x.call("LeaderboardSetLabel", &[lb, s(S_EMPTY)]);
    assert!(
        !x.qb().leaderboards.frame(lbid).unwrap().title_shown,
        "空串→ShowTitle(0)"
    );
    x.call("LeaderboardSetLabel", &[lb, s(S_TITLE)]);
    x.call("LeaderboardSetLabelColor", &[lb, i(1), i(2), i(3), i(4)]);
    assert!(items(x).iter().all(|it| it.label_color == 0x0401_0203));
    assert_eq!(
        x.qb().leaderboards.frame(lbid).unwrap().default_label_color,
        0x0401_0203
    );
    x.call("LeaderboardSetValueColor", &[lb, i(5), i(6), i(7), i(8)]);
    assert!(items(x).iter().all(|it| it.value_color == 0x0805_0607));
    x.call("LeaderboardSetStyle", &[lb, b(false), b(true), b(false)]);
    {
        let f = x.qb().leaderboards.frame(lbid).unwrap();
        assert!(!f.default_show_label && f.default_show_value && !f.default_show_icon);
        assert!(!f.title_shown, "第一 bool 写标题显隐");
    }
    assert!(items(x)
        .iter()
        .all(|it| (!it.show_label, it.show_value, !it.show_icon) == (true, true, true)));
    assert_eq!(
        x.qb().leaderboards.get(lbid).unwrap().show_label,
        Some(false)
    );
    x.call("LeaderboardSetSizeByItemCount", &[lb, i(30)]);
    assert_eq!(
        x.qb().leaderboards.frame(lbid).unwrap().size_by_item_count,
        30
    );
    x.call("LeaderboardSetSizeByItemCount", &[lb, i(5)]);
    assert_eq!(
        x.qb().leaderboards.frame(lbid).unwrap().size_by_item_count,
        5
    );
    // 排序（Label＝ASCII 字节序大小写敏感）。
    let labels = |x: &Ctx| {
        items(x)
            .iter()
            .map(|it| Py::s(&it.label))
            .collect::<Vec<_>>()
    };
    let values = |x: &Ctx| items(x).iter().map(|it| it.value).collect::<Vec<_>>();
    let players = |x: &Ctx| items(x).iter().map(|it| it.player_slot).collect::<Vec<_>>();
    // 条目 0 的 label 已由上一步改为 TRIGSTR 展开文本（UTF-8 首字节 0xE4 > 'a'）。
    x.call("LeaderboardSortItemsByLabel", &[lb, b(true)]);
    assert_eq!(
        labels(x),
        [
            Py::s("Alpha"),
            Py::s("Beta"),
            Py::s("alpha"),
            Py::s("任务七")
        ]
    );
    x.call("LeaderboardSortItemsByLabel", &[lb, b(false)]);
    assert_eq!(
        labels(x),
        [
            Py::s("任务七"),
            Py::s("alpha"),
            Py::s("Beta"),
            Py::s("Alpha")
        ]
    );
    x.call("LeaderboardSortItemsByValue", &[lb, b(true)]);
    assert_eq!(values(x), [-5, 10, 77, 100]);
    x.call("LeaderboardSortItemsByValue", &[lb, b(false)]);
    assert_eq!(values(x), [100, 77, 10, -5]);
    x.call("LeaderboardSortItemsByPlayer", &[lb, b(true)]);
    assert_eq!(players(x), [0, 2, 3, 4]);
    x.call("LeaderboardSortItemsByPlayer", &[lb, b(false)]);
    assert_eq!(players(x), [4, 3, 2, 0]);
    // 删项。
    x.call("LeaderboardRemoveItem", &[lb, i(-1)]);
    x.call("LeaderboardRemoveItem", &[lb, i(99)]);
    assert_eq!(
        x.call("LeaderboardGetItemCount", &[lb]).value,
        4,
        "负/越界静默"
    );
    x.call("LeaderboardRemoveItem", &[lb, i(0)]);
    assert_eq!(players(x), [3, 2, 0]);
    x.call("LeaderboardRemovePlayerItem", &[lb, pl(2)]);
    assert_eq!(players(x), [3, 0]);
    x.call("LeaderboardRemovePlayerItem", &[lb, pl(9)]);
    assert_eq!(
        x.call("LeaderboardGetItemCount", &[lb]).value,
        2,
        "未命中玩家静默"
    );
    // 每玩家绑定槽与本地玩家显示门（local_slot=1）。
    assert_eq!(
        x.call("PlayerGetLeaderboard", &[pl(1)]).value,
        0,
        "未绑定→0"
    );
    assert_eq!(x.call("PlayerGetLeaderboard", &[nul()]).value, 0);
    x.call("PlayerSetLeaderboard", &[pl(0), lb]);
    assert_eq!(x.call("PlayerGetLeaderboard", &[pl(0)]).value, lb.value);
    assert_eq!(
        x.call("IsLeaderboardDisplayed", &[lb]).value,
        0,
        "非本地玩家绑定不自动显"
    );
    x.call("LeaderboardDisplay", &[lb, b(true)]);
    assert_eq!(
        x.call("IsLeaderboardDisplayed", &[lb]).value,
        0,
        "非本地玩家绑定板被忽略"
    );
    assert_eq!(
        x.qb().hud.leaderboard_display_log,
        Vec::<(u32, bool)>::new()
    );
    x.call("PlayerSetLeaderboard", &[pl(1), lb]);
    assert_eq!(
        x.call("IsLeaderboardDisplayed", &[lb]).value,
        1,
        "本地玩家绑定→自动显示"
    );
    assert_eq!(x.qb().hud.active_leaderboard, Some(lbid));
    assert_eq!(x.qb().hud.leaderboard_display_log, vec![(lbid, true)]);
    x.call("LeaderboardDisplay", &[lb, b(false)]);
    assert_eq!(x.call("IsLeaderboardDisplayed", &[lb]).value, 0);
    assert_eq!(x.qb().hud.active_leaderboard, None);
    assert_eq!(
        x.qb().hud.leaderboard_display_log,
        vec![(lbid, true), (lbid, false)]
    );
    x.call("LeaderboardClear", &[lb]);
    assert_eq!(x.call("LeaderboardGetItemCount", &[lb]).value, 0);
    x.call("DestroyLeaderboard", &[lb]);
    assert_eq!(x.call("IsLeaderboardDisplayed", &[lb]).value, 0);
    assert_eq!(x.call("LeaderboardGetItemCount", &[lb]).value, 0);
}

pub fn multiboard_flow(x: &mut Ctx) {
    let mb = x.call("CreateMultiboard", &[]);
    assert_eq!(mb.kind, slot_kind::HANDLE);
    let mbid = (mb.value.wrapping_sub(MULTIBOARD_HANDLE_BASE)) as u32;
    assert_eq!(mbid, 1);
    assert_eq!(x.call("MultiboardGetRowCount", &[mb]).value, 0);
    assert_eq!(x.call("MultiboardGetColumnCount", &[mb]).value, 0);
    assert_eq!(
        x.call("MultiboardGetTitleText", &[mb]).value,
        S_EMPTY as i32,
        "缺省空串→字面量 \"\" 的 id"
    );
    // 批量 setter：缺省缓存＋全格覆写。
    x.call("MultiboardSetItemsValue", &[mb, s(S_DEF_VAL)]);
    x.call("MultiboardSetItemsIcon", &[mb, s(S_DEF_ICON)]);
    x.call(
        "MultiboardSetItemsValueColor",
        &[mb, i(0x11), i(0x22), i(0x33), i(0x44)],
    );
    x.call("MultiboardSetItemsWidth", &[mb, r(0.08)]);
    x.call("MultiboardSetItemsStyle", &[mb, b(false), b(true)]);
    {
        let f = x.qb().multiboards.frame(mbid).unwrap();
        assert_eq!(
            (f.default_value.as_str(), f.default_icon.as_str()),
            ("DEF_VAL", "DEF_ICON")
        );
        assert_eq!(
            (f.default_color, f.default_width.to_bits()),
            (0x4411_2233, 0.08f32.to_bits())
        );
        assert_eq!((f.default_show_value, f.default_show_icon), (false, true));
    }
    x.call("MultiboardSetRowCount", &[mb, i(3)]);
    x.call("MultiboardSetColumnCount", &[mb, i(2)]);
    assert_eq!(
        (
            x.call("MultiboardGetRowCount", &[mb]).value,
            x.call("MultiboardGetColumnCount", &[mb]).value
        ),
        (3, 2)
    );
    {
        // 行建于 colCount=0 时零格；随后扩列——新列拷 5 项缺省、不拷 defaultValue。
        let e = &x.qb().multiboards.frame(mbid).unwrap().rows[0].cells[0];
        assert_eq!(
            (
                e.value.as_str(),
                e.icon.as_str(),
                e.value_color,
                e.width.to_bits()
            ),
            ("", "DEF_ICON", 0x4411_2233, 0.08f32.to_bits())
        );
        assert_eq!((e.show_value, e.show_icon), (false, true));
    }
    // 代理句柄：GetItem 持板引用＋坐标；单项 setter 查格。
    for (r, c) in [(0, 0), (1, 1)] {
        let it = x.call("MultiboardGetItem", &[mb, i(r), i(c)]);
        assert_eq!(it.kind, slot_kind::HANDLE);
        assert_ne!(it.value, 0);
        x.call("MultiboardSetItemValue", &[it, s(S_R0C0)]);
    }
    let cell = |x: &Ctx, r: usize, c: usize| {
        x.qb()
            .multiboards
            .get_element(mbid, r as i32, c as i32)
            .unwrap()
            .clone()
    };
    assert_eq!(cell(x, 0, 0).value, "R0C0");
    assert_eq!(cell(x, 1, 1).value, "R0C0");
    let it11 = x.call("MultiboardGetItem", &[mb, i(1), i(1)]);
    x.call("MultiboardSetItemIcon", &[it11, s(S_TRIG)]);
    assert_eq!(
        cell(x, 1, 1).icon,
        "任务七",
        "MultiboardSetItemIcon 经 TRIGSTR 展开"
    );
    x.call("MultiboardSetItemStyle", &[it11, b(false), b(false)]);
    assert_eq!(
        (cell(x, 1, 1).show_value, cell(x, 1, 1).show_icon),
        (false, false)
    );
    x.call(
        "MultiboardSetItemValueColor",
        &[it11, i(0x10), i(0x20), i(0x30), i(0x40)],
    );
    assert_eq!(cell(x, 1, 1).value_color, 0x4010_2030);
    x.call("MultiboardSetItemWidth", &[it11, r(0.125)]);
    assert_eq!(cell(x, 1, 1).width.to_bits(), 0.125f32.to_bits());
    // GetItem 不校验越界：越界代理句柄照建；单项 setter 越界静默。
    let oob = x.call("MultiboardGetItem", &[mb, i(9), i(9)]);
    assert_ne!(oob.value, 0, "越界坐标仍分配代理句柄");
    let neg = x.call("MultiboardGetItem", &[mb, i(-1), i(0)]);
    assert_ne!(neg.value, 0);
    let before = format!("{:?}", x.qb());
    x.call("MultiboardSetItemValue", &[oob, s(S_BETA)]);
    x.call("MultiboardSetItemIcon", &[neg, s(S_BETA)]);
    assert_eq!(before, format!("{:?}", x.qb()), "越界查格静默");
    // ReleaseItem 仅释句柄，不删格。
    x.call("MultiboardReleaseItem", &[it11]);
    assert_eq!(cell(x, 1, 1).value, "R0C0", "网格单元不受 ReleaseItem 影响");
    // 标题。
    x.call("MultiboardSetTitleText", &[mb, s(S_TRIG)]);
    assert_eq!(
        x.qb().multiboards.get(mbid).unwrap().title,
        "任务七",
        "MultiboardSetTitleText 经 TRIGSTR 展开"
    );
    x.call(
        "MultiboardSetTitleTextColor",
        &[mb, i(0x112), i(-1), i(0x34), i(0x80)],
    );
    assert_eq!(
        x.qb().multiboards.get(mbid).unwrap().title_color,
        0x8012_FF34
    );
    // 显示／压制／最小化。
    assert_eq!(x.call("IsMultiboardDisplayed", &[mb]).value, 0);
    assert_eq!(x.call("IsMultiboardMinimized", &[mb]).value, 0);
    x.call("MultiboardDisplay", &[mb, b(true)]);
    assert_eq!(x.call("IsMultiboardDisplayed", &[mb]).value, 1);
    assert_eq!(x.qb().hud.active_multiboard, Some(mbid));
    assert_eq!(
        x.qb().hud.multiboard_set_log,
        vec![Some(mbid)],
        "显示＝挂入 CGameUI+0x3ac（SetMultiboard）"
    );
    assert!(x.qb().multiboard_effectively_visible());
    x.call("MultiboardSuppressDisplay", &[b(true)]);
    assert!(x.qb().hud.multiboard_suppressed, "CGameUI+0x3b0");
    assert_eq!(
        x.qb().hud.multiboard_set_log,
        vec![Some(mbid), Some(mbid)],
        "以 +0x3ac 重调 SetMultiboard"
    );
    assert!(!x.qb().multiboard_effectively_visible(), "压制位遮蔽");
    assert_eq!(
        x.call("IsMultiboardDisplayed", &[mb]).value,
        1,
        "压制不改代理 +0x28"
    );
    x.call("MultiboardSuppressDisplay", &[b(false)]);
    assert!(!x.qb().hud.multiboard_suppressed);
    assert_eq!(
        x.qb().hud.multiboard_set_log,
        vec![Some(mbid), Some(mbid), Some(mbid)]
    );
    x.call("MultiboardMinimize", &[mb, b(true)]);
    assert_eq!(x.call("IsMultiboardMinimized", &[mb]).value, 1);
    assert_eq!(x.qb().hud.minimized_pref_3c, 0, "0x1a0387 写偏好槽 0x3c=0");
    x.call("MultiboardMinimize", &[mb, b(false)]);
    assert_eq!(x.call("IsMultiboardMinimized", &[mb]).value, 0);
    assert_eq!(x.qb().hud.minimized_pref_3c, 1, "0x1a0388 写偏好槽 0x3c=1");
    x.call("MultiboardDisplay", &[mb, b(false)]);
    assert_eq!(x.call("IsMultiboardDisplayed", &[mb]).value, 0);
    assert_eq!(x.qb().hud.active_multiboard, None);
    // Clear＝SetRowCount(0)→SetColumnCount(0)；缩行走原版递增下标残留（3 行→残留 1 行）。
    x.call("MultiboardClear", &[mb]);
    assert_eq!(
        (
            x.call("MultiboardGetRowCount", &[mb]).value,
            x.call("MultiboardGetColumnCount", &[mb]).value
        ),
        (0, 0)
    );
    {
        let f = x.qb().multiboards.frame(mbid).unwrap();
        assert_eq!(
            (f.row_count_field, f.col_count, f.rows.len()),
            (0, 0, 1),
            "残留行不随逻辑行数裁剪"
        );
        assert!(f.rows[0].cells.is_empty(), "残留行尾格已释放");
    }
    x.call("DestroyMultiboard", &[mb]);
    assert_eq!(x.call("IsMultiboardDisplayed", &[mb]).value, 0);
    assert_eq!(x.call("MultiboardGetRowCount", &[mb]).value, 0);
}
