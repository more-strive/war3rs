//! w3proto 解码面 fuzz：TCP 帧与录像流上的任意字节都可能是输入。
//! 三条 decode 全打：ClientMsg / ServerMsg / Order（录像指令流）。
//! 种子双向：合法消息的编码变异（保持前缀合法性的形变）+ 纯随机
//! 小缓冲（截断/畸形形状）。

mod common;

use common::{assert_no_panic, iters};
use w3fuzz::mutate::Mutator;
use w3proto::{ClientMsg, ClientView, Order, RejectCode, ServerMsg};

const SEED: u64 = 0x5052_4F54_6F7A_7A7A; // "PROTozzz"

#[test]
fn proto_decode_never_panic() {
    let seeds: Vec<Vec<u8>> = vec![
        ClientMsg::Join {
            name: "w3fuzz".into(),
        }
        .encode(),
        ClientMsg::JoinSpectate {
            name: "spec".into(),
        }
        .encode(),
        // 4.1 鉴权形（tag 4：名字 + 16B 令牌）
        ClientMsg::JoinTok {
            name: "tok".into(),
            token: [0x5A; 16],
        }
        .encode(),
        ClientMsg::Commands {
            ack_tick: 7,
            orders: vec![Order::Stop { unit: 3 }],
        }
        .encode(),
        ServerMsg::GameOver { winner: 1 }.encode(),
        ServerMsg::Rejected {
            code: RejectCode::Budget,
        }
        .encode(),
    ];
    for (si, s) in seeds.iter().enumerate() {
        for i in 0..iters(150) {
            let mut m = Mutator::new(SEED ^ ((si as u64 + 1) * 0x1000) ^ i as u64);
            let data = m.variant(s, 4, 256);
            assert_no_panic("proto-seed", SEED, i, || {
                let _ = ClientMsg::decode(&data);
                if let Ok(msg) = ServerMsg::decode(&data) {
                    feed_view(&msg);
                }
                let _ = Order::decode(&data);
            });
        }
    }
    // 纯随机小缓冲（畸形/截断帧形状）
    for i in 0..iters(400) {
        let mut m = Mutator::new(SEED.wrapping_mul(31).wrapping_add(i as u64));
        let data = m.small_buffer(48);
        assert_no_panic("proto-rand", SEED, i, || {
            let _ = ClientMsg::decode(&data);
            if let Ok(msg) = ServerMsg::decode(&data) {
                feed_view(&msg);
            }
            let _ = Order::decode(&data);
        });
    }
}

/// 成功解码的下行帧再喂视图状态机——快照/增量/终局三分支的 apply 路径
fn feed_view(msg: &ServerMsg) {
    let mut view = ClientView::new();
    view.apply(msg);
    let _ = view.has(0);
}
