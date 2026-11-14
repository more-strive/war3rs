use super::*;

#[test]
fn class_table_invariants() {
    for c in CLASSES.iter() {
        if !c.slots.is_empty() {
            assert_eq!(
                c.slot_count as usize,
                c.slots.len(),
                "{} 全槽类槽数=slots 长度",
                c.name
            );
        }
    }
    // 槽数分层锚（E-0118 事实①）。
    assert_eq!(find_class("CBattleNetMain").unwrap().slot_count, 57);
    assert_eq!(find_class("CBattleNetChatroom").unwrap().slot_count, 57);
    assert_eq!(find_class("CBattleNetSubPanel").unwrap().slot_count, 61);
    assert_eq!(find_class("CBattleNetChatPanel").unwrap().slot_count, 61);
    assert_eq!(find_class("CBattleNetFriendsPane").unwrap().slot_count, 68);
    assert_eq!(find_class("CBattleNetUserListBox").unwrap().slot_count, 95);
    assert_eq!(
        find_class("CBattleNetUserListBoxItem").unwrap().slot_count,
        73
    );
    assert_eq!(find_class("CBattleNetInfoEvent").unwrap().slot_count, 2);
    assert_eq!(find_class("CBattleNetInfoEvent").unwrap().sub_vtable, None);
    // 有次表的类共 26（33 类中 Data/InfoEvent 等 2 槽类无次表）。
    assert_eq!(
        CLASSES.iter().filter(|c| c.sub_vtable.is_some()).count(),
        26
    );
}

#[test]
fn screen_head_base_slots() {
    // Main/Chatroom 头 6 槽基座（slot1=逐类 dtor 不在基座常量）。
    for name in ["CBattleNetMain", "CBattleNetChatroom"] {
        let c = find_class(name).unwrap();
        assert_eq!(c.slots[0], SLOT0_SCALAR_DELETE, "{name} slot0");
        assert_eq!(c.slots[2], SLOT2_OBSERVER_REG, "{name} slot2");
        assert_eq!(c.slots[4], SLOT4_HOST_SET, "{name} slot4=host-set");
        assert_eq!(c.slots[5], SLOT5_FIRE_GUARD, "{name} slot5");
    }
    let main = find_class("CBattleNetMain").unwrap();
    assert_eq!(main.slots[3], MAIN_SLOT3, "Main slot3 分发体");
    let chatroom = find_class("CBattleNetChatroom").unwrap();
    assert_eq!(chatroom.slots[3], CHATROOM_SLOT3, "Chatroom slot3 分发体");
    // slot4 与 NetGlue 屏差异（host-set 包装 vs 直中转）。
    assert_ne!(SLOT4_HOST_SET, 0x6f05_62e0);
}

#[test]
fn case_tables_invariants() {
    assert_eq!(MAIN_CASES.len(), 26);
    assert_eq!(CHATROOM_CASES.len(), 8);
    assert_eq!(CHATPANEL_CASES.len(), 67);
    let tables: [&[CaseEntry]; 3] = [&MAIN_CASES, &CHATROOM_CASES, &CHATPANEL_CASES];
    for table in tables {
        let ids: Vec<u32> = table.iter().map(|c| c.case_id).collect();
        let mut sorted = ids.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), ids.len(), "case 号唯一");
    }
    // Main 九按钮注册对直映锚（E-0118 二轮：case0-5/8/9/0x10/0x11）。
    let main_ids: Vec<u32> = MAIN_CASES.iter().map(|c| c.case_id).collect();
    for id in [0u32, 1, 3, 4, 5, 8, 9, 0x10, 0x11] {
        assert!(main_ids.contains(&id), "Main case {id:#x} 注册对直映在表");
    }
    // Chatroom 空消费 case 与表互斥。
    for e in CHATROOM_EMPTY_CASES {
        assert!(
            !CHATROOM_CASES.iter().any(|c| c.case_id == e),
            "空 case {e:#x} 不应有 handler"
        );
    }
}

#[test]
fn enter_gate_and_erratum() {
    assert_eq!(CHATROOM_ENTER_VT78, 0x6f2d_7b60);
    assert_eq!(POPUP_PRIMITIVE_0X200, 0x200);
    assert_eq!(MAIN_REG_COUNT, 10);
    assert_eq!(CHATROOM_REG_COUNT, 0, "Chatroom 零控件注册（上冒族）");
    assert_eq!(FADE_TIMER_RATE, 0.01);
    assert_eq!(FADE_TIMER_CTOR, 0x6f31_8130);
}

#[test]
fn chatpanel_semantics_cover_all_cases() {
    // 语义表与 VA 机械表同号空间：全覆盖、一一对应、handler 一致性由集成
    // 测试对摘要活档断言（此处守表结构不变量）。
    assert_eq!(CHATPANEL_CASE_SEMANTICS.len(), CHATPANEL_CASES.len());
    for (sem, entry) in CHATPANEL_CASE_SEMANTICS.iter().zip(CHATPANEL_CASES.iter()) {
        assert_eq!(sem.case_id, entry.case_id, "case 号同序");
    }
    // 具名行抽样（串锚/消费锚直映；余由集成测试对摘要逐行互证）。
    assert_eq!(
        chatpanel_case_semantics(0x10).unwrap().name,
        Some("BNET_STATUS_ANONSEARCH_CANCEL")
    );
    assert_eq!(
        chatpanel_case_semantics(0x1a).unwrap().name,
        Some("私聊/屏蔽命令族")
    );
    assert_eq!(
        chatpanel_case_semantics(0x21).unwrap().name,
        Some("CLAN_RANK_%d")
    );
    assert_eq!(
        chatpanel_case_semantics(0x3c).unwrap().name,
        Some("CControlSet 挂接体")
    );
    assert_eq!(
        chatpanel_case_semantics(0x03).unwrap().name,
        None,
        "不可证=形状级"
    );
    assert!(chatpanel_case_semantics(0x50).is_none(), "越界=None");
}
