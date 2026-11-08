//! 拒绝原因码的端到端：线格式往返 → 视图计数与最近原因；未知码必须拒收。
//! 类型册合并语义（R3 收口）：先到类型后见实体、离场清除、重见重发。

use crate::{ClientView, Delta, RejectCode, ServerMsg};

#[test]
fn reject_codes_roundtrip_and_update_view() {
    let codes = [
        RejectCode::NotYourUnit,
        RejectCode::StaleSeq,
        RejectCode::Budget,
        RejectCode::OutOfBounds,
        RejectCode::UnitDead,
        RejectCode::NoSuchUnit,
        RejectCode::NotInMatch,
    ];
    let mut view = ClientView::new();
    for (i, code) in codes.iter().enumerate() {
        let m = ServerMsg::Rejected { code: *code };
        // 线格式往返：客户端与服务端必须对同一张原因码表
        assert_eq!(ServerMsg::decode(&m.encode()).unwrap(), m);
        view.apply(&m);
        assert_eq!(view.last_reject, Some(*code));
        assert_eq!(view.rejected as usize, i + 1, "计数应当累加");
    }
    // 未知原因码要被当成坏负载，而不是映射成某个"差不多"的枚举
    assert!(ServerMsg::decode(&[5, 200]).is_err());
}

#[test]
fn entity_types_merge_purge_and_reentry() {
    let mut view = ClientView::new();
    // 首见序：类型册先到（服务器保证它在引入帧之前），实体随后入镜
    view.apply(&ServerMsg::EntityTypes(vec![(
        3,
        u32::from_be_bytes(*b"Hamg"),
    )]));
    view.apply(&ServerMsg::EntityTypes(vec![(
        9,
        u32::from_be_bytes(*b"hfoo"),
    )]));
    assert_eq!(view.rawcode(3), Some(u32::from_be_bytes(*b"Hamg")));
    assert_eq!(view.rawcode(9), Some(u32::from_be_bytes(*b"hfoo")));
    assert_eq!(view.rawcode(4), None, "未见实体无类型（防御面）");

    // 合并语义：同 id 重发覆盖（id 不复用，这是服务器侧重复下发的幂等）
    view.apply(&ServerMsg::EntityTypes(vec![(
        9,
        u32::from_be_bytes(*b"orai"),
    )]));
    assert_eq!(view.rawcode(9), Some(u32::from_be_bytes(*b"orai")));

    // 离场即忘：Delta.removed 同步清除类型册——重见时服务器会重新下发
    view.apply(&ServerMsg::Delta(Delta {
        tick: 5,
        removed: vec![3],
        upsert: vec![],
        events: vec![],
    }));
    assert_eq!(view.rawcode(3), None, "removed 同步清类型");
    assert_eq!(view.rawcode(9), Some(u32::from_be_bytes(*b"orai")));

    // 重见重发：新一条类型册 + 实体回来，类型恢复
    view.apply(&ServerMsg::EntityTypes(vec![(
        3,
        u32::from_be_bytes(*b"Hamg"),
    )]));
    assert_eq!(view.rawcode(3), Some(u32::from_be_bytes(*b"Hamg")));
}

#[test]
fn chat_lines_append_and_evict_oldest() {
    use crate::view::CHAT_LOG_CAP;
    let mut view = ClientView::new();
    assert!(view.chats.is_empty(), "开局无聊天");
    for i in 0..CHAT_LOG_CAP + 3 {
        view.apply(&ServerMsg::Chat {
            player: (i % 16) as u8,
            text: format!("line{i}"),
        });
    }
    // 环形缓冲：只留最近 CHAT_LOG_CAP 条，最旧的被挤出
    assert_eq!(view.chats.len(), CHAT_LOG_CAP);
    assert_eq!(view.chats.front().unwrap().1, "line3");
    assert_eq!(
        view.chats.back().unwrap(),
        &(10u8, "line10".to_string()),
        "槽号照实保留（i=10 → 10%16 = 10）"
    );
}

/// 破坏物下行消费（轨道⑪ G3 下行腿）：整表覆盖（重连重发不残留旧表）
/// + 死亡增量原位翻位 + 未知 id 如实忽略（防御面不 panic 不入表）
#[test]
fn destructables_table_overwrite_and_kill_flip() {
    use crate::{DestructableDelta, Destructables, DestructibleEntry};
    let entry = |id: u32, alive: bool| DestructibleEntry {
        id,
        kind: i32::from_be_bytes(*b"NTtw"),
        variation: 0,
        x: 100,
        y: -40,
        z: 0,
        hp: 50,
        alive,
    };
    let mut view = ClientView::new();
    view.apply(&ServerMsg::Destructables(Destructables {
        entries: vec![entry(1, true), entry(2, true)],
    }));
    assert_eq!(view.destructibles.len(), 2);
    assert!(view.destructibles[&1].alive);

    // 死亡增量：原位翻 alive=false/hp=0；未知 id 忽略不入表
    view.apply(&ServerMsg::DestructableDelta(DestructableDelta {
        killed: vec![1, 99],
        born: Vec::new(),
    }));
    assert!(!view.destructibles[&1].alive, "死者应翻位");
    assert_eq!(view.destructibles[&1].hp, 0);
    assert!(view.destructibles[&2].alive, "邻树不受连坐");
    assert_eq!(view.destructibles.len(), 2, "未知 id 不得入表");

    // 重连整表：按当前存活位整表覆盖，旧表不残留
    view.apply(&ServerMsg::Destructables(Destructables {
        entries: vec![entry(2, true), entry(3, false)],
    }));
    assert_eq!(view.destructibles.len(), 2, "整表覆盖不残留");
    assert!(!view.destructibles.contains_key(&1));
    assert!(!view.destructibles[&3].alive, "重连整表如实带死位");

    // born 增量（建树下行腿）：出生条目插表即可见可吃；死亡位随条目
    // 如实（防御面——正常出生 alive=true）
    view.apply(&ServerMsg::DestructableDelta(DestructableDelta {
        killed: Vec::new(),
        born: vec![entry(9, true), entry(10, false)],
    }));
    assert_eq!(view.destructibles.len(), 4, "出生入表");
    assert!(view.destructibles[&9].alive, "出生树活位");
    assert!(!view.destructibles[&10].alive, "条目存活位如实透传");
    // 同拍 killed+born 合流：出生 id 与死者 id 独立互不干扰
    view.apply(&ServerMsg::DestructableDelta(DestructableDelta {
        killed: vec![2],
        born: vec![entry(11, true)],
    }));
    assert!(!view.destructibles[&2].alive, "同拍死者照常翻位");
    assert!(view.destructibles[&11].alive, "同拍新生者照常入表");
}

/// 地面物品册消费（G4 下行）：整表覆盖（变更才发的快照口径——拾取清空
/// 那拍空表也要清客户端地面层）
#[test]
fn ground_items_table_overwrite() {
    use crate::{GroundItemEntry, GroundItems};
    let entry = |id: u32| GroundItemEntry {
        id,
        code: i32::from_be_bytes(*b"rde1"),
        x: 10,
        y: -20,
    };
    let mut view = ClientView::new();
    view.apply(&ServerMsg::GroundItems(GroundItems {
        entries: vec![entry(1), entry(2)],
    }));
    assert_eq!(view.ground_items.len(), 2);
    // 拾取一件：全表只剩 id 2（快照口径，无逐条增删）
    view.apply(&ServerMsg::GroundItems(GroundItems {
        entries: vec![entry(2)],
    }));
    assert_eq!(view.ground_items.len(), 1);
    assert!(view.ground_items.contains_key(&2));
    // 拾到最后一件：空表到达 → 地面层清
    view.apply(&ServerMsg::GroundItems(GroundItems { entries: vec![] }));
    assert!(view.ground_items.is_empty(), "空表参与对拍——地面层清");
}
