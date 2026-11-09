//! 回放域验收：精确重放、逐 tick 检查点、分叉钉到 tick、起点哈希门。

use crate::model::{Record, ReplayError};
use crate::testkit::{encode_to_vec, scripted_match};

#[test]
fn replay_reproduces_the_match_exactly() {
    let r = scripted_match(400, 20);
    let pb = r.play().expect("同版本重放必须通过全部检查点");
    assert_eq!(pb.tick, 400);
    assert_eq!(pb.checkpoints, 20);
    assert_eq!(pb.orders, 40);
    assert_eq!(Some(pb.final_hash), r.end().map(|e| e.2));
}

/// 逐 tick 检查点（最细粒度）：同一 tick 内"命令在前、检查点在后"的顺序必须成立，
/// 否则每一 tick 都会报分叉——这是真踩过的坑（write 侧把检查点排到了命令前面）
#[test]
fn per_tick_checkpoints_replay_exactly() {
    let r = scripted_match(120, 1);
    let back = crate::Replay::decode(&encode_to_vec(&r)).unwrap();
    let pb = back.play().expect("逐 tick 检查点也必须精确重放");
    assert_eq!(
        pb.checkpoints, 120,
        "1..=120 各一个（本测试未记 tick 0 起点）"
    );
    assert_eq!(pb.tick, 120);
}

/// 结构合法但内容被改（校验和重算过）：回放必须精确定位到分叉的 tick，
/// 这正是这个格式存在的理由——不是"拒绝坏文件"，而是"钉住 bug 的 tick"
#[test]
fn divergence_is_pinpointed_to_the_tick() {
    let mut r = scripted_match(200, 20);
    // 把 tick 61 那条命令的目标坐标改掉（模拟"命令被错误记录/错误应用"）
    let mut patched = false;
    for rec in &mut r.records {
        if let Record::Order(o) = rec {
            if o.tick == 61 {
                if let w3proto::Order::Move { x, .. } = &mut o.order {
                    *x += 500; // 完全不同的落点
                    patched = true;
                }
            }
        }
    }
    assert!(patched, "测试前提：tick 61 应有命令");
    match r.play() {
        Err(ReplayError::Diverged { tick, .. }) => {
            // 命令在 t=61 生效，最迟 80（下一个检查点）必须暴露
            assert!((61..=80).contains(&tick), "分叉应落在 61..=80，实际 {tick}");
        }
        other => panic!("改过命令的录像不该顺利重放，实际 {other:?}"),
    }
}

#[test]
fn start_hash_mismatch_is_caught() {
    let mut r = scripted_match(20, 20);
    r.start_hash ^= 0xff;
    assert!(matches!(
        r.play(),
        Err(ReplayError::StartHashMismatch { .. })
    ));
}

/// 脚本局录像（serve --map 真图局）：本回放器不持有组装链，必须明确拒绝
/// 而不是误造一个内置 arena 世界然后在起点哈希上给出误导性的报错——
/// 那曾是真的：真图局录像被标成 SingleLane5v5，play() 起点必炸
#[test]
fn scripted_setup_is_rejected_with_host_hint() {
    let mut r = scripted_match(40, 20);
    r.setup = crate::model::Setup::ScriptedDota;
    assert!(matches!(r.play(), Err(ReplayError::ScriptedNeedsHost)));
}

/// 普攻杀树令族两换算臂同格锁（G2 攻击目标臂第二段；289「playback/
/// testkit 同格复刻」纪律的重放侧形态）：`to_sim_order` 换算臂（重放
/// 路径）与 testkit `order_to_wire` 录制臂（命令流写入路径）——纯 id
/// 面双向保真 + 排队包裹内令全链还原
#[test]
fn attack_tree_conversion_arms_roundtrip() {
    use crate::testkit::order_to_wire;
    use w3sim::Order as SimOrder;

    let proto = w3proto::Order::AttackTree {
        unit: 6,
        destructible: 1533,
    };
    // 重放路径：线上令 → sim 令（to_sim_order 单点）
    assert_eq!(
        super::to_sim_order(&proto),
        SimOrder::AttackTree {
            unit: 6,
            destructible: 1533
        }
    );
    // 录制路径：sim 令 → 线上令（testkit order_to_wire 单点）
    let sim = SimOrder::AttackTree {
        unit: 6,
        destructible: 1533,
    };
    assert_eq!(order_to_wire(&sim), proto);
    // 排队包裹全链：sim 内令 → wire 包裹 → 重放换算还原
    let wrapped = w3proto::Order::queued(proto).expect("杀树令应可排");
    assert_eq!(
        super::to_sim_order(&wrapped),
        SimOrder::Queued(
            w3sim::QueuedIntent::from_order(SimOrder::AttackTree {
                unit: 6,
                destructible: 1533
            })
            .expect("杀树令应可排")
        )
    );
}
