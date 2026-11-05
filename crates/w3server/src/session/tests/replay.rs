//! 录像语义：完整对局导出 → 落盘 → 读回 → 精确复现；半份录像拒出；
//! 篡改世界必须被回放抓到（这两个测试直接动 Match 的私有字段，
//! 所以放在 session 的子模块里）。

use super::*;
use crate::HASH_CHECKPOINT_EVERY;

/// ★ 录像的验收：一局打完 → 落盘 → 读回 → 在全新世界上重放，终局哈希必须一致
#[test]
fn replay_reproduces_the_whole_match() {
    let m = super::play_to_end(4_000);
    assert!(m.world().winner.is_some(), "测试前提：应分出胜负");
    let doc = m.replay_doc().expect("完整对局应能导出录像");
    assert!(!doc.records.is_empty());

    let dir = std::env::temp_dir();
    let path = dir.join(format!("w3server-replay-{}.w3r", std::process::id()));
    doc.save(&path).expect("落盘");
    let back = w3replay::Replay::open(&path).expect("读回");
    std::fs::remove_file(&path).ok();

    let pb = back.play().expect("回放必须精确复现");
    assert_eq!(pb.final_hash, m.world().hash(), "终局哈希必须一致");
    assert_eq!(pb.winner, m.world().winner);
    assert_eq!(pb.orders as usize, m.replay().len());
    assert!(
        pb.checkpoints > 10,
        "应有成规模的检查点，实际 {}",
        pb.checkpoints
    );
}

/// 对局没打完就不该有录像：半份录像会被误当成完整对局复现
#[test]
fn replay_unavailable_until_match_ends() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    for _ in 0..50 {
        m.tick();
        for p in 0..6u8 {
            m.drain(p);
        }
    }
    assert!(m.replay_doc().is_none(), "无终局就不导出");
}

/// world_mut 是"绕过一切校验改世界"的逃生口 —— 用了它，录像与世界的对应关系就断了。
/// 这里把这条代价钉成测试：回放必须报分叉，而不是默默跑完
#[test]
fn tampering_world_breaks_the_replay() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    for _ in 0..30 {
        m.tick();
        for p in 0..6u8 {
            m.drain(p);
        }
    }
    // 空降英雄：直接影响后续所有检查点
    m.world_mut()
        .entities
        .iter_mut()
        .find(|e| e.id == 3)
        .unwrap()
        .x = 1800.0;
    for _ in 0..40 {
        m.tick();
        for p in 0..6u8 {
            m.drain(p);
        }
    }
    // 强行伪造一个终局，好让 replay_doc 肯导出
    let t = m.world().tick;
    let h = m.world().hash();
    m.recorded_end = Some((t, Some(0), h));
    let doc = m.replay_doc().expect("伪造终局后可以导出");
    match doc.play() {
        Err(w3replay::ReplayError::Diverged { tick, .. }) => {
            assert!(
                tick >= HASH_CHECKPOINT_EVERY,
                "分叉应落在篡改之后的检查点，实际 {tick}"
            );
        }
        other => panic!("篡改过世界，回放不该通过，实际 {other:?}"),
    }
}

/// 检查点可以关（省 CPU），但关了之后的录像不能冒充"可校验"
#[test]
fn checkpoints_can_be_disabled() {
    let mut m = Match::new_3v3();
    m.set_hash_checkpoints(0);
    for p in 0..6u8 {
        m.drain(p);
    }
    for _ in 0..25 {
        m.tick();
        for p in 0..6u8 {
            m.drain(p);
        }
    }
    assert!(m.checkpoints.is_empty(), "关掉后不再累积检查点");
}

/// 脚本宿主局（serve --map）的录像必须如实导出 `ScriptedDota`——
/// 此前按 per_team>=5 误标 SingleLane5v5，重放器会造内置 arena 世界、
/// 在起点哈希上给出误导性报错（真图世界根本不是那个形状）
#[test]
fn scripted_match_exports_scripted_setup() {
    let world = std::sync::Arc::new(std::sync::Mutex::new(w3sim::World::new_single_lane_5v5()));
    let mut m = Match::new_scripted(world, Box::new(SyntheticPump));
    let t = m.world().tick;
    let h = m.world().hash();
    m.recorded_end = Some((t, Some(0), h)); // 伪造终局让 replay_doc 肯导出
    let doc = m.replay_doc().expect("脚本局也应能导出录像");
    assert_eq!(doc.setup, w3replay::Setup::ScriptedDota);
    // 内置形态不受影响：同 per_team 的 5v5 仍标 SingleLane5v5
    let mut lane = Match::new_5v5();
    let t = lane.world().tick;
    let h = lane.world().hash();
    lane.recorded_end = Some((t, Some(0), h));
    assert_eq!(
        lane.replay_doc().unwrap().setup,
        w3replay::Setup::SingleLane5v5
    );
}

/// 真人聊天链（第一百七十三刀）：聊天令经 Match 生效拍拦截——
/// ① 无条件受理（无单位面，拒单为空）；② 泵推进**前**收到
/// Pump::chat（提交序）；③ 记入录像命令流（重放保真——真人 `-ap`
/// 是模拟输入）；④ 世界零语义（实体数不变）
#[test]
fn chat_order_reaches_pump_and_replay() {
    use std::sync::{Arc, Mutex};
    struct RecPump {
        chats: Arc<Mutex<Vec<(u8, String)>>>,
    }
    impl crate::Pump for RecPump {
        fn pump(&mut self, world: &Arc<Mutex<World>>) -> Vec<SimEvent> {
            world.lock().expect("世界锁中毒").step()
        }
        fn chat(&mut self, player: u8, text: &str) {
            self.chats
                .lock()
                .expect("聊天账锁中毒")
                .push((player, text.into()));
        }
    }
    let world = Arc::new(Mutex::new(World::empty(w3sim::Arena::from_cells(
        8,
        8,
        vec![1; 64],
    ))));
    let chats: Arc<Mutex<Vec<(u8, String)>>> = Arc::new(Mutex::new(Vec::new()));
    let mut m = Match::new_scripted(
        Arc::clone(&world),
        Box::new(RecPump {
            chats: Arc::clone(&chats),
        }),
    );
    let ents0 = world.lock().expect("世界锁中毒").entities.len();
    let mut buf = [0u8; 63];
    buf[..3].copy_from_slice(b"-ap");
    let rs = m.submit(0, &[w3sim::Order::Chat { len: 3, buf }]);
    assert!(rs.is_empty(), "聊天令应无条件受理：{rs:?}");
    m.tick();
    assert_eq!(
        *chats.lock().expect("聊天账锁中毒"),
        vec![(0u8, "-ap".to_string())],
        "泵应在推进前收到聊天"
    );
    assert_eq!(
        world.lock().expect("世界锁中毒").entities.len(),
        ents0,
        "世界零语义"
    );
    assert!(
        matches!(
            m.replay().last().map(|r| &r.order),
            Some(w3sim::Order::Chat { .. })
        ),
        "聊天应记入录像命令流：{:?}",
        m.replay()
    );
}
