//! w3server 命令受理面 fuzz（ARCHITECTURE §6.7「命令校验模糊测试」）：
//! 恶意命令流打服务器，断言**拒绝且不崩**——服务器是唯一信任边界，
//! 这里被打的每一层（wire 解码 → 命令换算 → 受理闸 → 模拟应用）都
//! 面对不可信输入，一次 panic 就是一次可远程触发的宕机。
//!
//! 双路径（真实服务器吃到命令的两条来路各打一遍）：
//! 1. **wire 链**：变异 `ClientMsg::Commands` 的编码字节 → decode →
//!    `order_from_wire` → `Match::submit_seq` → `Match::tick`——与
//!    w3net 实况同径（传输层只搬运字节，语义全在这条链上）；
//! 2. **SimOrder 直构**：绕过 wire，直接构造 `w3sim::Order` 结构体，
//!    字段取对抗值（NaN/±Inf/极值坐标、u32::MAX 实体 id、怪
//!    ability/level 组合）——打 wire 层永远造不出来的形状（wire 的
//!    i16 量化天然夹坐标，直构路径暴露的是模拟 apply 本身的健壮性，
//!    也是未来内部调用者的防线）。
//!
//! 契约：① no-panic（逐迭代断言）；② **活性**——敌意批之后 `tick`
//! 仍在推进（服务器没被卡死）；③ 被拒是正常输出不是失败（拒因
//! 枚举本身就在被测）。

mod common;

use common::{assert_no_panic, iters};
use w3fuzz::mutate::Mutator;
use w3proto::{ClientMsg, Order};
use w3server::{order_from_wire, Match, SimOrder};

const SEED: u64 = 0x5352_5634_362E_3737; // "SRV4.77"（§6.7）

/// 一批合法种子令（全变体 × 边界值——变异的起点）
fn seed_orders_wire() -> Vec<u8> {
    let units = [0, 1, u32::MAX];
    // decode 侧命令批上限 64（encode 侧不设防的对称缺口顺带记档）——
    // 种子必须自洽，点位取对角 3×2 裁到 48 令
    let xs = [0i16, i16::MAX, i16::MIN];
    let ys = [0i16, i16::MIN];
    let mut orders = Vec::new();
    for &u in &units {
        orders.push(Order::Stop { unit: u });
        for (&x, &y) in xs.iter().zip(&ys) {
            orders.push(Order::Move { unit: u, x, y });
            orders.push(Order::AttackMove { unit: u, x, y });
        }
        orders.push(Order::Attack {
            unit: u,
            target: u ^ 0xFFFF,
        });
        orders.push(Order::Cast {
            unit: u,
            ability: i32::from_be_bytes(*b"AHbz"),
            level: 0,
            target: 0,
            x: 0,
            y: 0,
        });
        orders.push(Order::Cast {
            unit: u,
            ability: i32::MAX,
            level: u8::MAX,
            target: u32::MAX,
            x: i16::MAX,
            y: i16::MIN,
        });
    }
    ClientMsg::Commands {
        ack_tick: u32::MAX,
        orders,
    }
    .encode()
}

/// 路径一：wire 链全打（decode → 换算 → 受理 → 推进）
#[test]
fn server_ingest_wire_path_never_panic() {
    let seed_bytes = seed_orders_wire();
    // 种子自证：合法编码必须能走完链（否则变异体在空转）
    assert!(matches!(
        ClientMsg::decode(&seed_bytes),
        Ok(ClientMsg::Commands { .. })
    ));
    for i in 0..iters(200) {
        let mut m = Mutator::new(SEED.wrapping_add(i as u64));
        let data = m.variant(&seed_bytes, 6, 4096);
        let mut srv = Match::new_3v3();
        let player = srv.slots[i % srv.slots.len()].player;
        assert_no_panic("srv-wire", SEED, i, move || {
            let Ok(ClientMsg::Commands { orders, .. }) = ClientMsg::decode(&data) else {
                return; // 解码拒收是正常输出——本靶打的是解码之后的世界
            };
            let sim: Vec<SimOrder> = orders.iter().map(order_from_wire).collect();
            let _rejects = srv.submit_seq(player, 1, &sim);
            srv.tick();
        });
    }
}

/// 路径二：SimOrder 直构（对抗字段——wire 造不出的形状）+ 活性断言
#[test]
fn server_ingest_struct_path_never_panic_and_stays_alive() {
    let hostile: Vec<Vec<SimOrder>> = vec![
        vec![SimOrder::Move {
            unit: u32::MAX,
            x: f32::NAN,
            y: f32::NEG_INFINITY,
        }],
        vec![SimOrder::Move {
            unit: 0,
            x: f32::INFINITY,
            y: f32::MAX,
        }],
        vec![SimOrder::Move {
            unit: 0,
            x: f32::MIN,
            y: f32::MIN_POSITIVE,
        }],
        vec![SimOrder::Attack {
            unit: u32::MAX,
            target: u32::MAX,
        }],
        vec![SimOrder::AttackMove {
            unit: 7,
            x: -0.0,
            y: 1e30,
        }],
        vec![SimOrder::Cast {
            unit: 0,
            ability: i32::from_be_bytes(*b"AHbz"),
            level: 9,
            target: Some(u32::MAX),
            x: f32::NAN,
            y: f32::INFINITY,
        }],
        vec![SimOrder::Cast {
            unit: u32::MAX,
            ability: i32::MIN,
            level: u8::MAX,
            target: None,
            x: f32::MAX,
            y: f32::MIN,
        }],
        vec![
            SimOrder::Stop { unit: 0 },
            SimOrder::Move {
                unit: 0,
                x: 1e-38,
                y: -1e-38,
            },
            SimOrder::Attack { unit: 0, target: 1 },
        ],
    ];
    for i in 0..iters(120) {
        let mut m = Mutator::new(SEED ^ (i as u64 + 1).wrapping_mul(0x9E37_79B9));
        let mut srv = Match::new_3v3();
        let player = srv.slots[(i + 1) % srv.slots.len()].player;
        let hostile_batch = hostile[i % hostile.len()].clone();
        assert_no_panic("srv-struct", SEED, i, move || {
            // 固定敌意批 + 随机合法批交替（合法批走 mutate 产 wire 再解码，
            // 与路径一同源；敌意批直构）
            let _ = srv.submit_seq(player, 1, &hostile_batch);
            let buf = m.small_buffer(64);
            if let Some(Ok(ClientMsg::Commands { orders, .. })) =
                buf.split_first().map(|(_, t)| ClientMsg::decode(t))
            {
                let sim: Vec<SimOrder> = orders.iter().map(order_from_wire).collect();
                let _ = srv.submit_seq(player, 2, &sim);
            }
            let before = srv.world().tick;
            for _ in 0..8 {
                srv.tick();
            }
            assert!(
                srv.world().tick >= before + 8,
                "敌意批后服务器必须仍在推进（活性断言）"
            );
        });
    }
}
