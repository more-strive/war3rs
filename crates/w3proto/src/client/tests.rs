//! 上行线格式往返：Join 名字（含非 ASCII）/ 命令批三变体 / 带令牌加入。

use crate::{ClientMsg, Order};

#[test]
fn order_roundtrip() {
    let msgs = vec![
        ClientMsg::Join {
            name: "玩家一".into(),
        },
        ClientMsg::Commands {
            ack_tick: 1234,
            orders: vec![
                Order::Move {
                    unit: 7,
                    x: -8192,
                    y: 8191,
                },
                Order::Attack {
                    unit: 7,
                    target: 99999,
                },
                Order::Stop { unit: 7 },
            ],
        },
        // 4.1 鉴权：令牌 16 字节随名往返（tag 4 独立变体，老字节布局不动）
        ClientMsg::JoinTok {
            name: "玩家一".into(),
            token: [
                0xDE, 0xAD, 0xBE, 0xEF, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12,
            ],
        },
    ];
    for m in msgs {
        assert_eq!(ClientMsg::decode(&m.encode()).unwrap(), m);
    }
}

/// 聊天令（真人聊天链）：变长线格式（只传 len 字节）往返逐字节稳定；
/// 中文 UTF-8 直通；便捷构造超 63 字节截断（v1 上限假设档）
#[test]
fn chat_order_roundtrip() {
    for text in ["-ap", "-random", "中文聊天测试", ""] {
        let o = Order::chat(text);
        assert_eq!(o.chat_text(), text, "便捷读回应还原原文");
        let mut wire = Vec::new();
        o.encode_into(&mut wire);
        // 变长：线字节数 = tag + len + 实际字节数（空串 2 字节）
        assert_eq!(wire.len(), 2 + text.len());
        let (back, n) = Order::decode(&wire).unwrap();
        assert_eq!(n, wire.len(), "解码应恰好消耗");
        assert_eq!(back, o, "往返稳定");
    }
    // 超 63 字节截断：构造面截（len=63），读回即前 63 字节
    let long = "x".repeat(100);
    let o = Order::chat(&long);
    assert_eq!(o.chat_text().len(), 63);
    let mut wire = Vec::new();
    o.encode_into(&mut wire);
    assert_eq!(wire.len(), 2 + 63, "线格式不携带截断尾巴");
    assert_eq!(Order::decode(&wire).unwrap().0, o);
}

/// 令牌载荷的拒收面：截断（<16 字节）必须报错而不是 panic/静默
#[test]
fn join_token_truncated_is_rejected() {
    let full = ClientMsg::JoinTok {
        name: "甲".into(),
        token: [7u8; 16],
    }
    .encode();
    for cut in [full.len() - 1, full.len() - 8] {
        assert!(
            ClientMsg::decode(&full[..cut]).is_err(),
            "截断到 {cut} 应被拒"
        );
    }
}
