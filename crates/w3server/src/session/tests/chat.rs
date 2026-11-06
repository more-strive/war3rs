//! 聊天广播（真人聊天链下行半边，214 刀）：生效拍全员同发——含发送者
//! 回显与观察位，序 = (player, seq) 升序；空拍不广播。

use super::*;
use w3sim::Order as SO;
#[test]
fn chat_broadcasts_to_all_seats_and_observers() {
    fn so_chat(text: &str) -> SO {
        let bytes = text.as_bytes();
        let len = bytes.len().min(63) as u8;
        let mut buf = [0u8; 63];
        buf[..bytes.len().min(63)].copy_from_slice(&bytes[..len as usize]);
        SO::Chat { len, buf }
    }

    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p); // 吃掉开局 Welcome，只留本拍新增消息
    }
    // 观察位 9 建表（wire 层 join 观察位的同款两件：名册 + outbox）
    m.observers.insert(9);
    m.outbox.insert(9, Vec::new());

    // 槽 2 与槽 4 同拍各发一条：生效序 (player, seq) 升序 = 广播序
    assert!(m.submit(2, &[so_chat("-ap")]).is_empty());
    assert!(m.submit(4, &[so_chat("gl hf")]).is_empty());
    m.tick();

    for p in 0..6u8 {
        let msgs = m.drain(p);
        let chats: Vec<&ServerMsg> = msgs
            .iter()
            .filter(|m| matches!(m, ServerMsg::Chat { .. }))
            .collect();
        assert_eq!(
            chats,
            vec![
                &ServerMsg::Chat {
                    player: 2,
                    text: "-ap".into()
                },
                &ServerMsg::Chat {
                    player: 4,
                    text: "gl hf".into()
                },
            ],
            "玩家 {p} 应按序收到两条广播（含发送者回显）"
        );
    }
    // 观察位同收（看直播也要看得到聊天）
    let obs = m.drain(9);
    assert_eq!(
        obs.iter()
            .filter(|m| matches!(m, ServerMsg::Chat { .. }))
            .count(),
        2,
        "观察位应收到两条聊天广播"
    );

    // 空拍不广播：下一拍无聊天令，各 outbox 零 Chat
    m.tick();
    for p in 0..6u8 {
        assert!(
            !m.drain(p)
                .iter()
                .any(|m| matches!(m, ServerMsg::Chat { .. })),
            "无聊天令的拍不应出现广播"
        );
    }
}
