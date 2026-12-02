//! Q1 任务系统向量驱动（探针 `run_q1_quest` L232–L383，34 组）。
//!
//! 驱动只负责「按探针源序把同一串操作打到产品上并登记观察值」；检查名、预期值、
//! `specs`／`flag_natives` 数据表与 `m.call` 实参全部取自探针原文。

#![allow(dead_code)]

use super::driver::*;
use super::harness::*;
use super::probe::*;
use war3::world_runtime::quest_board::quest::{Quest, QuestItem, QuestStore};

pub struct Q1 {
    pub got: Got,
    pub env: Env,
    /// q[0] 终态 flags（摘要行「q[0] 终态 flags=…」二次对拍面）。
    pub q0_final_flags: u32,
}

pub fn run(probe: &str, calls: &[Call]) -> Q1 {
    let specs = probe_list(probe, "specs");
    let flag_natives = probe_list(probe, "flag_natives");
    // rig 句柄表：`handle_map = {0: 0, 1: q_ptrs[0]}`／`qitem_map[10] = qi1`。
    let q0_handle = num_after(probe, "handle_map = {0: 0,") as u32;
    let qi_handle = num_after(probe, "qitem_map[") as u32;
    let mut env = Env::new();
    let mut got = Got::new();
    let mut qs = QuestStore::new();
    let mut cur = Cursor::new(calls);

    // 1.1 构造初值（L236–L252）。
    cur.skip(0x6F200FD0); // CQuestManager ctor 0x6f200fd0
    rec(
        &mut got,
        "q1_qm_vt",
        Py::i(QuestStore::ENGINE_VTABLE as i64),
    );
    rec(&mut got, "q1_qm_list1_empty", ints(qs.order()));
    rec(&mut got, "q1_qm_list2_empty", ints(qs.manager_item_nodes()));
    cur.skip(0x6F200E00); // CQuest ctor 0x6f200e00
    let q = Quest::new();
    rec(&mut got, "q1_q_vt", Py::i(Quest::ENGINE_VTABLE as i64));
    rec(&mut got, "q1_q_flags_init0", Py::i(q.flags as i64));
    rec(&mut got, "q1_q_items_empty", ints(&q.items));
    cur.skip(0x6F200F20); // CQuestItem ctor 0x6f200f20
    let qi = QuestItem::new();
    rec(&mut got, "q1_qi_vt", Py::i(QuestItem::ENGINE_VTABLE as i64));
    rec(&mut got, "q1_qi_flags_init0", Py::i(qi.flags as i64));

    // 1.2 CQuestManager_CreateQuest(enabled, discovered, required) 0x6f20e070（L305–L317）。
    let mut q_ptrs: Vec<u32> = Vec::new();
    for row in specs.items() {
        let r = row.items();
        let mut e = env.clone();
        for (k, v) in [
            ("en", &r[0]),
            ("disc", &r[1]),
            ("req", &r[2]),
            ("exp_flags", &r[3]),
        ] {
            e.insert(k.to_string(), v.clone());
        }
        let a = cur.peek_args(0x6F20E070, &e);
        assert_eq!(a.len(), 3, "CreateQuest 三实参");
        assert_eq!(&a[..3], &r[..3], "探针 CreateQuest 实参须与 specs 行一致");
        let id = qs.create_quest(a[0].as_i64() != 0, a[1].as_i64() != 0, a[2].as_i64() != 0);
        q_ptrs.push(id);
        env.insert("q_ptrs".to_string(), ints(&q_ptrs));
        rec(
            &mut got,
            &fmt_fstring("q1_create_{en}_{disc}_{req}_flags", &e),
            Py::i(qs.quest(id).unwrap().flags as i64),
        );
    }
    cur.advance();
    rec(&mut got, "q1_qm_tail_order", ints(qs.order()));
    let q0 = q_ptrs[0];

    // 1.3 5 对 QuestSet*/IsQuest*＋null 门（L325–L345）。
    let bounds = section_lines(probe);
    let is_calls = var_calls(probe, "is_va", bounds[0].0, bounds[0].1);
    let set_calls = var_calls(probe, "set_va", bounds[0].0, bounds[0].1);
    assert_eq!(
        is_calls.len(),
        3,
        "is_va 三静态调用点：null／clear 读／set 读"
    );
    assert_eq!(set_calls.len(), 2, "set_va 两静态调用点：clear 写／set 写");
    assert_eq!(set_calls[0][1], Py::Int(0), "首写为清位");
    assert_eq!(set_calls[1][1], Py::Int(1), "次写为置位");
    for row in flag_natives.items() {
        let r = row.items();
        let mut e = env.clone();
        for (k, v) in [
            ("name", &r[0]),
            ("set_va", &r[1]),
            ("is_va", &r[2]),
            ("bit", &r[3]),
        ] {
            e.insert(k.to_string(), v.clone());
        }
        // 探针数据表与注册表互证：set_va/is_va 即对应 native 的 fn VA。
        let n = r[0].as_str().to_string();
        assert_eq!(
            war3::jass::native(&format!("QuestSet{n}")).unwrap().fn_va,
            r[1].as_u32(),
            "QuestSet{n}"
        );
        assert_eq!(
            war3::jass::native(&format!("IsQuest{n}")).unwrap().fn_va,
            r[2].as_u32(),
            "IsQuest{n}"
        );
        let bit = r[3].as_u32();
        assert_eq!(is_calls[0][0], Py::Int(0), "null 句柄读");
        rec(
            &mut got,
            &fmt_fstring("q1_is_{name}_null", &e),
            Py::i(qs.flag(0, bit) as i64),
        );
        assert_eq!(set_calls[0][0].as_u32(), q0_handle);
        assert!(qs.set_flag(q0, bit, set_calls[0][1].as_i64() != 0));
        assert_eq!(is_calls[1][0].as_u32(), q0_handle);
        rec(
            &mut got,
            &fmt_fstring("q1_flag_{name}_clear", &e),
            tup(&[
                Py::i(qs.flag(q0, bit) as i64),
                Py::i((qs.quest(q0).unwrap().flags & bit) as i64),
            ]),
        );
        assert_eq!(set_calls[1][0].as_u32(), q0_handle);
        assert!(qs.set_flag(q0, bit, set_calls[1][1].as_i64() != 0));
        assert_eq!(is_calls[2][0].as_u32(), q0_handle);
        rec(
            &mut got,
            &fmt_fstring("q1_flag_{name}_set", &e),
            tup(&[
                Py::i(qs.flag(q0, bit) as i64),
                Py::i((qs.quest(q0).unwrap().flags & bit) as i64),
            ]),
        );
    }
    let q0_final_flags = qs.quest(q0).unwrap().flags;

    // 1.4 CQuest_AddItem 0x6f1d9ea0 尾插两子项＋QuestItemSetCompleted（L347–L362）。
    cur.skip(0x6F200F20); // CQuestItem ctor（循环体内）
    let qi1 = qs.new_item();
    let qi2 = qs.new_item();
    env.insert("qi1".to_string(), Py::i(qi1 as i64));
    env.insert("qi2".to_string(), Py::i(qi2 as i64));
    let a = cur.take(0x6F1D9EA0, &env);
    assert_eq!(a.len(), 1);
    assert!(qs.add_item(q0, a[0].as_u32()));
    let a = cur.take(0x6F1D9EA0, &env);
    assert_eq!(a.len(), 1);
    assert!(qs.add_item(q0, a[0].as_u32()));
    rec(
        &mut got,
        "q1_quest_items_tail_order",
        ints(&qs.quest(q0).unwrap().items),
    );
    // qitem_map：句柄 10 ↔ qi1。
    let lookup = |h: u32| if h == qi_handle as u32 { qi1 } else { h };
    let a = cur.take(0x6F1E8310, &env);
    rec(
        &mut got,
        "q1_qitem_init_completed",
        Py::i(qs.item_completed(lookup(a[0].as_u32())) as i64),
    );
    let a = cur.take(0x6F1F24D0, &env);
    assert!(qs.set_item_completed(lookup(a[0].as_u32()), a[1].as_i64() != 0));
    let a = cur.take(0x6F1E8310, &env);
    rec(
        &mut got,
        "q1_qitem_set_completed",
        Py::i(qs.item_completed(lookup(a[0].as_u32())) as i64),
    );
    let a = cur.take(0x6F1E8310, &env);
    assert_eq!(a[0], Py::Int(0), "null 句柄读");
    rec(
        &mut got,
        "q1_qitem_null_completed",
        Py::i(qs.item_completed(0) as i64),
    );

    // 1.5 CQuestManager_DestroyQuest 0x6f210430（L364–L380）。
    let a = cur.take(0x6F210430, &env);
    assert_eq!(a[0], Py::i(q0 as i64));
    qs.destroy_quest(q0);
    rec(&mut got, "q1_destroy_unlinks_quest", ints(qs.order()));
    rec(
        &mut got,
        "q1_destroy_children_only_not_self",
        ints(&qs.destroy_requests),
    );
    rec(
        &mut got,
        "q1_destroy_clears_items",
        ints(&qs.quest(q0).unwrap().items),
    );
    assert!(cur.done(), "Q1 段 m.call 调用点须全部消费");

    Q1 {
        got,
        env,
        q0_final_flags,
    }
}
