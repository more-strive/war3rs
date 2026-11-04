//! 上行线格式往返：Join 名字（含非 ASCII）/ 命令批三变体。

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
    ];
    for m in msgs {
        assert_eq!(ClientMsg::decode(&m.encode()).unwrap(), m);
    }
}
