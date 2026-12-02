//! Q2 排行板向量驱动（探针 `run_q2_leaderboard` L399–L569，32 组）。
//!
//! 队色＝探针 rig 的替身表（`color_table` 写入式，非引擎真值）；产品侧 `add_item` 的队色为
//! 显式实参（引擎读取体 `FUN_6f3266a0` 未入档）。

#![allow(dead_code)]

use std::collections::BTreeMap;

use super::driver::*;
use super::harness::*;
use super::probe::*;
use war3::world_runtime::quest_board::leaderboard::{
    Leaderboard, LeaderboardFrame, LeaderboardItemData, SortKey,
};
use war3::world_runtime::quest_board::{pack_argb, QuestBoardState};

pub fn run(probe: &str, calls: &[Call]) -> (Got, Env) {
    let sample_items = probe_list(probe, "sample_items");
    // 队色 stub：`m.w32(color_table + slot * 4, <式>)`，槽数取自 `for slot in range(N)`。
    let needle = "m.w32(color_table + slot * 4, ";
    let stub = {
        let at = probe.find(needle).expect("探针缺队色 stub");
        let rest = &probe[at + needle.len()..];
        let line = rest[..rest.find('\n').unwrap()].trim();
        // 行尾多出的右括号属于 `m.w32(...)` 调用本身，按括号配平剥除。
        let extra = line.matches(')').count() - line.matches('(').count();
        assert!(extra > 0, "队色 stub 行括号配平：{line}");
        line[..line.len() - extra].to_string()
    };
    let slots = num_after(probe, "for slot in range(");
    let mut team: BTreeMap<i64, u32> = BTreeMap::new();
    for slot in 0..slots {
        let mut e = Env::new();
        e.insert("slot".to_string(), Py::i(slot));
        team.insert(slot, eval(&stub, &e).as_u32());
    }
    let exp_c2_slot = num_after(probe, "exp_c2 = m.r32(color_table +");

    let mut st = QuestBoardState::new();
    for (slot, color) in &team {
        st.team_colors.insert(*slot as i32, *color);
    }
    let mut env = Env::new();
    let mut got = Got::new();
    let mut cur = Cursor::new(calls);

    // 2.1 构造初值（L404–L414）。
    cur.skip(0x6F2008B0); // CLeaderboardWar3 ctor 0x6f2008b0
    let proxy = Leaderboard::new();
    rec(
        &mut got,
        "q2_proxy_vt",
        Py::i(Leaderboard::ENGINE_VTABLE as i64),
    );
    rec(
        &mut got,
        "q2_proxy_lb_null",
        // `[proxy+0x24]` 帧指针：未懒建＝空指针 0。
        Py::i(proxy.frame.is_some() as i64),
    );
    cur.skip(0x6F381E50); // CLeaderboard ctor 0x6f381e50
    {
        let frame = LeaderboardFrame::new();
        rec(
            &mut got,
            "q2_lb_vt",
            Py::i(LeaderboardFrame::ENGINE_VTABLE as i64),
        );
        rec(
            &mut got,
            "q2_lb_def_colors",
            tup(&[
                Py::i(frame.default_label_color as i64),
                Py::i(frame.default_value_color as i64),
            ]),
        );
        rec(
            &mut got,
            "q2_lb_def_styles",
            tup(&[
                Py::i(frame.default_show_label as i64),
                Py::i(frame.default_show_value as i64),
                Py::i(frame.default_show_icon as i64),
            ]),
        );
        rec(
            &mut got,
            "q2_lb_def_size",
            Py::i(frame.size_by_item_count as i64),
        );
    }
    let lb = st.leaderboards.create();
    env.insert("lb_proxy".to_string(), Py::i(lb as i64));
    // rig：`m.w32(lb + 0x178, lb_list)`＋`m.w32(lb_proxy + 0x24, lb)`＝懒建门 0x6f214320 建帧。
    st.leaderboards.ensure_frame(lb);

    // 2.2 CLB_AddItem 0x6f38d2b0 ×5（L431–L455）。
    for row in sample_items.items() {
        let r = row.items();
        let mut e = env.clone();
        for (k, v) in [("p_lbl", &r[0]), ("val", &r[1]), ("pslot", &r[2])] {
            e.insert(k.to_string(), v.clone());
        }
        let a = cur.peek_args(0x6F38D2B0, &e);
        assert_eq!(a.len(), 3, "AddItem 三实参");
        // 实参 `val & 0xFFFFFFFF` 为 32 位位型——按位型归一后与数据表行比对。
        assert_eq!(
            norm(&Py::Tuple(a[..3].to_vec())),
            norm(&Py::Tuple(r[..3].to_vec())),
            "探针 AddItem 实参须与 sample_items 行一致"
        );
        let slot = a[2].as_i64();
        assert!(st.leaderboards.add_item(
            lb,
            a[0].as_str(),
            a[1].as_u32() as i32,
            slot as i32,
            team[&slot]
        ));
    }
    cur.advance();
    let a = cur.take(0x6F398EA0, &env);
    assert!(a.is_empty());
    let a = cur.take(0x6F398ED0, &env);
    assert_eq!(a, vec![Py::Int(0)], "取 item[0]");
    {
        let f = st.leaderboards.frame(lb).unwrap();
        rec(&mut got, "q2_add_count", Py::i(f.items.len() as i64));
        let it = &f.items[0];
        rec(&mut got, "q2_item0_label", Py::s(&it.label));
        rec(&mut got, "q2_item0_value", Py::i(it.value as i64));
        rec(
            &mut got,
            "q2_item0_styles",
            tup(&[
                Py::i(it.show_label as i64),
                Py::i(it.show_value as i64),
                Py::i(it.show_icon as i64),
            ]),
        );
        rec(&mut got, "q2_item0_player", Py::i(it.player_slot as i64));
    }
    env.insert("exp_c2".to_string(), Py::i(team[&exp_c2_slot] as i64));
    {
        let it = &st.leaderboards.frame(lb).unwrap().items[0];
        rec(
            &mut got,
            "q2_item0_teamcolor",
            tup(&[Py::i(it.label_color as i64), Py::i(it.value_color as i64)]),
        );
    }

    // 2.3 GetPlayerIndex 0x6f399340（L458–L459）。
    for (name, _tag) in [("q2_player_idx_p3", 3), ("q2_player_idx_miss", 9)] {
        let a = cur.take(0x6F399340, &env);
        assert_eq!(a.len(), 1);
        let idx = st
            .leaderboards
            .get_player_index(lb, a[0].as_i64() as i32)
            .unwrap_or(-1);
        rec(&mut got, name, Py::i(idx as i64));
    }

    // 2.4 ARGB8888 打包（LeaderboardSetItemLabelColor 0x6f1eff90／ValueColor 0x6f1f0070，L462–L472）。
    let lb_handle = num_after(probe, "lb_proxy if mach.mu.reg_read(xr.UC_X86_REG_ECX) ==") as u32;
    let argb = |a: &[Py]| {
        assert_eq!(a.len(), 6, "颜色 native 六实参");
        assert_eq!(a[0].as_u32(), lb_handle, "句柄↔lb_proxy");
        (
            a[1].as_i64() as i32,
            pack_argb(
                a[2].as_i64() as i32,
                a[3].as_i64() as i32,
                a[4].as_i64() as i32,
                a[5].as_i64() as i32,
            ),
        )
    };
    let (idx, color) = argb(&cur.take(0x6F1EFF90, &env));
    assert!(st.leaderboards.set_item_label_color(lb, idx, color));
    let (idx, color) = argb(&cur.take(0x6F1F0070, &env));
    assert!(st.leaderboards.set_item_value_color(lb, idx, color));
    {
        let it = &st.leaderboards.frame(lb).unwrap().items[0];
        rec(
            &mut got,
            "q2_argb_label_trunc",
            Py::i(it.label_color as i64),
        );
        rec(
            &mut got,
            "q2_argb_value_exact",
            Py::i(it.value_color as i64),
        );
    }
    cur.skip(0x6F398ED0); // read_lb_rows 体内取项（L478）

    // 2.5 SortItems ×6（L484–L510）。
    fn sel_value(i: &LeaderboardItemData) -> Py {
        Py::i(i.value as i64)
    }
    fn sel_player(i: &LeaderboardItemData) -> Py {
        Py::i(i.player_slot as i64)
    }
    fn sel_label(i: &LeaderboardItemData) -> Py {
        Py::s(&i.label)
    }
    let sorts: [(u32, SortKey, &str, &str, fn(&LeaderboardItemData) -> Py); 3] = [
        (
            0x6F3B5480,
            SortKey::Value,
            "q2_sort_val_asc",
            "q2_sort_val_desc",
            sel_value,
        ),
        (
            0x6F3B5460,
            SortKey::Player,
            "q2_sort_player_asc",
            "q2_sort_player_desc",
            sel_player,
        ),
        (
            0x6F3B5440,
            SortKey::Label,
            "q2_sort_label_asc",
            "q2_sort_label_desc",
            sel_label,
        ),
    ];
    for (va, key, asc_name, desc_name, sel) in sorts {
        let a = cur.take(va, &env);
        assert_eq!(a, vec![Py::Int(1)], "升序调用实参");
        assert!(st.leaderboards.sort_items(lb, key, true));
        rec(
            &mut got,
            asc_name,
            Py::List(
                st.leaderboards
                    .frame(lb)
                    .unwrap()
                    .items
                    .iter()
                    .map(sel)
                    .collect(),
            ),
        );
        let a = cur.take(va, &env);
        assert_eq!(a, vec![Py::Int(0)], "降序调用实参");
        assert!(st.leaderboards.sort_items(lb, key, false));
        rec(
            &mut got,
            desc_name,
            Py::List(
                st.leaderboards
                    .frame(lb)
                    .unwrap()
                    .items
                    .iter()
                    .map(sel)
                    .collect(),
            ),
        );
    }

    // 2.6 RemoveItem（负／越界静默、合法）→RemovePlayerItem→Clear（L512–L522）。
    for _ in 0..2 {
        let a = cur.take(0x6F3ACC70, &env);
        assert_eq!(a.len(), 1);
        assert!(
            !st.leaderboards.remove_item(lb, a[0].as_u32() as i32),
            "越界须静默"
        );
    }
    rec(
        &mut got,
        "q2_remove_oob_noop",
        Py::i(st.leaderboards.frame(lb).unwrap().items.len() as i64),
    );
    let a = cur.take(0x6F3ACC70, &env);
    assert!(st.leaderboards.remove_item(lb, a[0].as_i64() as i32));
    let a = cur.take(0x6F399340, &env);
    rec(
        &mut got,
        "q2_remove_idx0",
        tup(&[
            Py::i(st.leaderboards.frame(lb).unwrap().items.len() as i64),
            Py::i(
                st.leaderboards
                    .get_player_index(lb, a[0].as_i64() as i32)
                    .unwrap_or(-1) as i64,
            ),
        ]),
    );
    let a = cur.take(0x6F3ACC90, &env);
    assert!(st.leaderboards.remove_player_item(lb, a[0].as_i64() as i32));
    let a = cur.take(0x6F399340, &env);
    rec(
        &mut got,
        "q2_remove_player3",
        tup(&[
            Py::i(st.leaderboards.frame(lb).unwrap().items.len() as i64),
            Py::i(
                st.leaderboards
                    .get_player_index(lb, a[0].as_i64() as i32)
                    .unwrap_or(-1) as i64,
            ),
        ]),
    );
    let a = cur.take(0x6F38F5C0, &env);
    assert!(a.is_empty());
    assert!(st.leaderboards.clear(lb));
    rec(
        &mut got,
        "q2_clear_count0",
        Py::i(st.leaderboards.frame(lb).unwrap().items.len() as i64),
    );

    // 2.7 PlayerSetLeaderboard 0x6f1f1f00／LeaderboardDisplay 0x6f1efd70（L524–L568）。
    let local_slot = num_after(probe, "m.w32(gs + 0x28,");
    let p0_slot = num_after(probe, "m.w32(p0 + 0x30,");
    let p1_slot = num_after(probe, "m.w32(p1 + 0x30,");
    assert_eq!(local_slot, p1_slot, "rig：本地玩家＝p1");
    let p_handles = {
        let at = probe.find("p_map = {").expect("探针缺 p_map");
        let rest = &probe[at..];
        rest[..rest.find('}').unwrap()].to_string()
    };
    let ph = all_nums(&p_handles);
    assert_eq!(ph.len(), 2, "p_map 两句柄");
    let (h0, h1) = (ph[0], ph[1]);
    // Q1 的 rig 亦写过 `m.w32(bkt + 0x14, idx)`／`m.w32(bkt + 0x18, tag)`——取末次（本段）。
    let pair = (
        num_after_last(probe, "m.w32(bkt + 0x14,"),
        num_after_last(probe, "m.w32(bkt + 0x18,"),
    );
    // 绑定槽读数：rig 以代理桶 (idx, tag) 表达对象身份；未绑定＝空槽 (-1, -1)。
    let pair_of = |st: &QuestBoardState, slot: i64| -> Py {
        match st.player_leaderboard(slot as i32) {
            Some(id) => {
                assert_eq!(id, lb, "绑定对象须为本排行榜");
                Py::List(vec![Py::i(pair.0), Py::i(pair.1)])
            }
            None => Py::List(vec![Py::i(-1), Py::i(-1)]),
        }
    };
    let log = |st: &QuestBoardState| -> Py {
        Py::List(
            st.hud
                .leaderboard_display_log
                .iter()
                .map(|(id, flag)| tup(&[Py::i(*id as i64), Py::i(*flag as i64)]))
                .collect(),
        )
    };
    let local = Some(local_slot as i32);
    let a = cur.take(0x6F1F1F00, &env);
    assert_eq!(a, vec![Py::Int(h0), Py::i(lb_handle as i64)]);
    st.player_set_leaderboard(p0_slot as i32, lb, local);
    rec(&mut got, "q2_psetlb_nonlocal_slot", pair_of(&st, p0_slot));
    rec(&mut got, "q2_psetlb_nonlocal_nodisp", log(&st));
    let a = cur.take(0x6F1EFD70, &env);
    assert_eq!(a[0].as_u32(), lb_handle);
    st.leaderboard_display_local_gated(lb, a[1].as_i64() != 0, local);
    rec(&mut got, "q2_lbdisp_nonlocal_ignored", log(&st));
    let a = cur.take(0x6F1F1F00, &env);
    assert_eq!(a, vec![Py::Int(h1), Py::i(lb_handle as i64)]);
    st.player_set_leaderboard(p1_slot as i32, lb, local);
    rec(&mut got, "q2_psetlb_local_slot", pair_of(&st, p1_slot));
    rec(&mut got, "q2_psetlb_local_autodisp", log(&st));
    let a = cur.take(0x6F1EFD70, &env);
    assert_eq!(a[0].as_u32(), lb_handle);
    st.leaderboard_display_local_gated(lb, a[1].as_i64() != 0, local);
    rec(&mut got, "q2_lbdisp_local_hide", log(&st));
    assert!(cur.done(), "Q2 段 m.call 调用点须全部消费");

    (got, env)
}
