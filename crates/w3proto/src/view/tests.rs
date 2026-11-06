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
