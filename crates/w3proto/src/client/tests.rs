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
