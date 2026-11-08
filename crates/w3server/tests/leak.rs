//! ★ 信息泄漏测试（ARCHITECTURE §6.1）——本项目存在的核心理由，进 CI
//!
//! 断言：
//! 1. 任一玩家的下行帧**只含其队伍视野内的实体**（几何 oracle，与过滤实现独立）；
//! 2. **事件负载**不引用任何该玩家此刻无从知晓的 id；
//! 3. 增量帧要求删除的实体必须是该玩家已知的；
//! 4. 客户端按帧合并出来的状态，与"此刻可见状态"完全一致（增量的正确性）；
//! 5. **迷雾残影不携带最后所见之外的任何字节**——冻结对账 + 雾中实况的字节金丝雀。

use std::collections::{BTreeMap, BTreeSet};
use w3proto::{Delta, EntityId, EntityState, GameEvent, ServerMsg, Snapshot};
use w3server::{bots, Match, ViewAudit};

/// 跑完整局（0 队推进 / 1 队挂机），逐帧校验可见性、事件负载与增量重建
#[test]
fn full_match_no_leak_and_ends() {
    let mut m = Match::new_3v3();
    let players: Vec<(u8, u8)> = m.slots.iter().map(|s| (s.player, s.team)).collect();
    for (p, _) in &players {
        m.drain(*p); // 丢弃 Welcome
    }
    let mut views: BTreeMap<u8, ViewAudit> = players
        .iter()
        .map(|(p, t)| (*p, ViewAudit::new(*t)))
        .collect();

    let mut ticks = 0u32;
    let mut frames = 0u64;
    let mut keyframes = 0u64;
    let mut deltas = 0u64;
    let mut died_events = 0u64;
    let mut got_game_over: Vec<u8> = Vec::new();
    while m.world().winner.is_none() {
        assert!(ticks < 40_000, "对局应在限定 tick 内结束");
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            let rejects = m.submit(p, &[o]);
            assert!(
                rejects.is_empty(),
                "tick {} 机器人指令被拒: {:?}（指令 {:?}）",
                m.world().tick,
                rejects,
                o
            );
        }
        // tick 开始时的可见集合 = 该玩家此刻合法已知的上界；
        // tick 结束后再取一份 post：残影必须"确在雾中"就靠它判定
        let pre: Vec<BTreeSet<EntityId>> = (0..2).map(|t| m.visible_ids(t)).collect();
        m.tick();
        ticks += 1;
        let post: Vec<BTreeSet<EntityId>> = (0..2).map(|t| m.visible_ids(t)).collect();

        for (p, team) in &players {
            let view = views.get_mut(p).expect("每个玩家都有视角");
            for msg in m.drain(*p) {
                match &msg {
                    ServerMsg::Snapshot(s) => {
                        frames += 1;
                        keyframes += 1;
                        for ev in &s.events {
                            if matches!(ev, GameEvent::Died { .. }) {
                                died_events += 1;
                            }
                        }
                        view.apply_snapshot(
                            &m.world(),
                            &pre[*team as usize],
                            &post[*team as usize],
                            s,
                        )
                        .unwrap_or_else(|leak| panic!("{leak}（玩家 {p} 下行）"));
                    }
                    ServerMsg::Delta(d) => {
                        frames += 1;
                        deltas += 1;
                        for ev in &d.events {
                            if matches!(ev, GameEvent::Died { .. }) {
                                died_events += 1;
                            }
                        }
                        view.apply_delta(
                            &m.world(),
                            &pre[*team as usize],
                            &post[*team as usize],
                            d,
                        )
                        .unwrap_or_else(|leak| panic!("{leak}（玩家 {p} 下行）"));
                    }
                    ServerMsg::GameOver { winner: 0 } => got_game_over.push(*p),
                    ServerMsg::GameOver { .. } => panic!("胜者应为西队"),
                    // 类型册（R3 收口）：id 集来自与快照同一份 cur（可见集 ∪
                    // 残影台账），泄漏面已被上面两臂审计；这里只记账不重建
                    ServerMsg::EntityTypes(_) => {}
                    // 英雄面板（3.14 第二件）：自家编成数据按玩家定向——
                    // 合成局（本测试）不出现；出现也不重建世界
                    ServerMsg::HeroPanel(_) | ServerMsg::AbilityTexts { .. } => {}
                    // 商店目录（商店面 v1）：全玩家广播的编成数据——同上
                    ServerMsg::ShopCatalog(_) => {}
                    // 计分板（162 刀）：同上（合成局不出现）
                    ServerMsg::Scoreboard(_) => {}
                    ServerMsg::PlayerUnits(_) => {}
                    // 玩家资源（W5 资源下行）：合成局无脚本经济，不出现
                    ServerMsg::PlayerResources(_) => {}
                    // 英雄冷却（W5 冷却下行）：合成局无脚本画像，不出现
                    ServerMsg::Cooldowns(_) => {}
                    // 聊天广播（真人聊天链下行）：纯事件消息零实体负载——
                    // 合成局机器人不发聊天，本测试不应出现
                    ServerMsg::Chat { .. } => {}
                    // 破坏物下行（G3 下行腿）：静态地形件全可见（GAMEPLAY
                    // §三语义档）——无迷雾泄漏面；合成局零破坏物不发空册
                    ServerMsg::Destructables(_) | ServerMsg::DestructableDelta(_) => {}
                    // 地面物品下行（G4 下行腿）：物品全可见假设档（GAMEPLAY
                    // §三）——无迷雾泄漏面；合成局空表一发后零流量
                    ServerMsg::GroundItems(_) => {}
                    // 这个测试只喂合法命令，不该出现拒绝；真出现了要当失败看
                    ServerMsg::Rejected { code } => panic!("合法命令被拒：{code:?}"),
                    ServerMsg::Welcome { .. } => unreachable!("Welcome 只在开局"),
                }
            }
            // 增量正确性：客户端重建的状态 == 该队此刻的可见状态。
            // 例外：facing 的 KEEP 哨兵（255）按设计由客户端解析为上次值——
            // 服务端原始态与重建态在这一个字段上**应当**不同
            let mut expected = m.visible_state(*team);
            for (id, st) in expected.iter_mut() {
                if st.facing == w3proto::FACING_KEEP {
                    st.facing = view.known.get(id).map_or(0, |k| k.facing);
                }
            }
            assert_eq!(
                view.known,
                expected,
                "tick {} 玩家 {p} 的增量重建与实际可见状态不一致",
                m.world().tick
            );
        }
    }
    assert_eq!(m.world().winner, Some(0), "推进方应获胜");
    assert!(frames > 0 && deltas > 0 && keyframes > 0, "两种帧都应出现");
    assert!(
        deltas > keyframes,
        "增量应占多数（关键帧 {keyframes}，增量 {deltas}）"
    );
    // 回归：Died 事件曾因 post 世界 + pre 下标错位被全部吞掉（单局 0 条）
    assert!(died_events > 0, "整局必须送达阵亡事件，实际 0 条");
    assert_eq!(
        got_game_over,
        vec![0, 1, 2, 3, 4, 5],
        "所有玩家应收到 GameOver"
    );
}

/// 带宽：增量必须显著小于逐 tick 全量（同一局、同一批命令）
#[test]
fn delta_is_much_smaller_than_full_snapshots() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    let (mut delta_bytes, mut full_frames, mut frame_bytes) = (0u64, 0u64, 0u64);
    for _ in 0..600 {
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            m.submit(p, &[o]);
        }
        m.tick();
        for p in 0..6u8 {
            for msg in m.drain(p) {
                frame_bytes += msg.encode().len() as u64;
                match msg {
                    ServerMsg::Snapshot(_) => full_frames += 1,
                    ServerMsg::Delta(d) => {
                        delta_bytes += d.upsert.len() as u64 * 30;
                    }
                    _ => {}
                }
            }
        }
    }
    assert!(frame_bytes > 0);
    assert!(
        full_frames <= 6 * (600 / w3server::KEYFRAME_INTERVAL as u64 + 2),
        "全量帧应只出现在关键帧周期：{full_frames}"
    );
    // 全量口径 = 每次可见实体数 × 30 B（21 B 基线 + mana 8 B + ghost/illusion 1 B）；
    // 实际下发字节应显著低于它。
    // 标定史：1/3 线系碰撞零值堆叠期（桥缝 collision:0.0）；ucol 真值 +
    // 方形档位（六十八刀）与图内 SLK 影子（七十刀）令单位真实散开走位，
    // 增量随之变大（实测 ~38% 全量）——带宽契约放宽到 <1/2 仍显著
    let full_equiv = 6 * 600 * 13 * 30;
    assert!(
        frame_bytes * 2 < full_equiv,
        "增量后下行应显著低于全量（<1/2）：实际 {frame_bytes} vs 全量口径 {full_equiv}"
    );
    assert!(delta_bytes < full_equiv / 2, "增量实体字节应远低于全量");
}

/// 丢帧/重连后必须能靠关键帧自愈：丢弃一次基线，下一帧就是全量
#[test]
fn keyframe_recovers_after_dropped_frames() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    // 先正常跑几帧建立增量基线
    for _ in 0..5 {
        m.tick();
        m.drain(0);
    }
    // 模拟传输层丢帧：标记该玩家需要关键帧
    m.mark_needs_keyframe(0);
    m.submit(
        0,
        &[w3server::SimOrder::Move {
            unit: 3,
            x: 200.0,
            y: 1024.0,
        }],
    );
    m.tick();
    let msgs = m.drain(0);
    let Some(ServerMsg::Snapshot(s)) = msgs.first() else {
        panic!("丢帧后首包必须是关键帧，实际 {msgs:?}");
    };
    // 关键帧是自包含的：实体数应等于该队此刻可见的实体数
    assert_eq!(s.entities.len(), m.visible_state(0).len());
}

/// 字节级金丝雀（§6.1"不含任何字节"的字面检查）：
/// 开局雾窗内（前 60 tick，无任何接触），东队古树与三英雄距西队 > 视野，
/// 其**完整实体记录字节**（30 B：id/kind/team/量化坐标/hp/max_hp/mana/max_mana/ghost/illusion 位）不得
/// 出现在西队任何玩家的下行里。
///
/// 用完整记录而非裸 id 扫描：4 字节 id 模式会与数值字段撞车
/// （如 hp=550 编码 26 02 00 00 内含 02 00 00 00），那是误报不是泄漏；
/// 30 字节记录含 kind/team/坐标组合，结构上不可能自然产生。
#[test]
fn canary_hidden_entity_records_absent_from_downlink() {
    use w3proto::EntityKind;

    // 用服务器同款编码器构造"假如泄漏了会出现的字节"
    let record_of = |id: u32, kind: EntityKind, x: i16, y: i16, hp: u32| {
        let probe = ServerMsg::Snapshot(Snapshot {
            tick: 0,
            entities: vec![EntityState {
                id,
                kind,
                team: 1,
                x,
                y,
                hp,
                max_hp: hp,
                mana: 0,
                max_mana: 0,
                ghost: false,
                illusion: false,
                action: Default::default(),
                facing: 255,
            }],
            events: vec![],
        })
        .encode();
        // 头部 = tag(1) + tick(4) + count(2)；记录长 30（mana 8 B + ghost/illusion）
        probe[7..7 + 30].to_vec()
    };
    // 东古树 id 2 @ (1920,1024) hp 2000；东英雄 4/6/8 @ (1856, y) hp 1500
    let needles: Vec<(u32, Vec<u8>)> = vec![
        (2, record_of(2, EntityKind::Ancient, 1920, 1024, 2000)),
        (4, record_of(4, EntityKind::Hero, 1856, 896, 1500)),
        (6, record_of(6, EntityKind::Hero, 1856, 1024, 1500)),
        (8, record_of(8, EntityKind::Hero, 1856, 1152, 1500)),
    ];

    let mut m = Match::new_3v3();
    let west: Vec<u8> = m
        .slots
        .iter()
        .filter(|s| s.team == 0)
        .map(|s| s.player)
        .collect();
    for p in 0..6u8 {
        m.drain(p);
    }
    for _ in 0..60 {
        m.tick();
        for p in &west {
            for msg in m.drain(*p) {
                let bytes = msg.encode();
                for (id, needle) in &needles {
                    assert!(
                        !bytes.windows(30).any(|w| w == needle.as_slice()),
                        "隐藏实体 {id} 的完整记录出现在玩家 {p} 的下行中"
                    );
                }
            }
        }
    }
}

/// 隐身金丝雀（v1.3）：东影袭者（id 8，永久隐身）站进西队的普通视野圈内——
/// 贴着西英雄——它的完整实体记录**一个字节都不许**出现在西队下行里。
/// 真视圈（西古树 700）内的现形是正向验收，由 lib 内单测覆盖
#[test]
fn canary_invisible_hero_record_absent_even_in_plain_sight() {
    // 与上面的金丝雀同款 needle 构造：完整 30 B 记录，含 kind/team/坐标组合
    let record_of = |x: i16, y: i16| -> Vec<u8> {
        let probe = ServerMsg::Snapshot(Snapshot {
            tick: 0,
            entities: vec![EntityState {
                id: 8,
                kind: w3proto::EntityKind::Hero,
                team: 1,
                x,
                y,
                hp: 1500,
                max_hp: 1500,
                mana: 0,
                max_mana: 0,
                ghost: false,
                illusion: false,
                action: Default::default(),
                facing: 255,
            }],
            events: vec![],
        })
        .encode();
        probe[7..7 + 30].to_vec()
    };

    let mut m = Match::new_3v3();
    let west: Vec<u8> = m
        .slots
        .iter()
        .filter(|s| s.team == 0)
        .map(|s| s.player)
        .collect();
    for p in 0..6u8 {
        m.drain(p);
    }
    // 西英雄 3 挪到中线（距西古树 >700，真视外），东影袭者 8 贴它身旁 50：
    // 视野 1200 内、真视 700 外——"眼皮底下的隐形"
    m.world_mut()
        .entities
        .iter_mut()
        .find(|e| e.id == 3)
        .unwrap()
        .x = 900.0;
    m.world_mut()
        .entities
        .iter_mut()
        .find(|e| e.id == 8)
        .unwrap()
        .x = 950.0;
    m.world_mut()
        .entities
        .iter_mut()
        .find(|e| e.id == 8)
        .unwrap()
        .y = 1024.0;
    let needle = record_of(950, 1024); // 量化是 1:1 取整，位置不会动（无人攻击、无指令）
                                       // 30 tick（< 首波兵 50，场上无人会动它）：扫西队全部下行
    for _ in 0..30 {
        m.tick();
        for p in &west {
            for msg in m.drain(*p) {
                let bytes = msg.encode();
                assert!(
                    !bytes.windows(30).any(|w| w == needle.as_slice()),
                    "隐身单位（普通视野内）的记录出现在玩家 {p} 的下行中"
                );
            }
        }
    }
    // 对照组：同一单位挪进西古树真视圈 → 必须现形（可见性语义的正向钉子）
    m.world_mut()
        .entities
        .iter_mut()
        .find(|e| e.id == 8)
        .unwrap()
        .x = 228.0;
    assert!(
        m.visible_ids(0).contains(&8),
        "真视圈内隐身单位应现形（对照组失败说明金丝雀本身没对准语义）"
    );
}

/// 残影的端到端验收：实见 → 成影 → 雾中实况变化。
/// 残影必须逐位冻结（ViewAudit 对账），且"雾中实况"的完整记录（两种残影位取值）
/// 一个字节都不得出现在下行里；这一局里没有任何东西会替残影刷新，直到重新照亮。
#[test]
fn ghost_carries_no_fresh_information() {
    let mut m = Match::new_3v3();
    for p in 0..6u8 {
        m.drain(p);
    }
    let mut audit = ViewAudit::new(0);

    // 西英雄 3 前压到东古树旁：实见（首帧关键帧）
    m.world_mut()
        .entities
        .iter_mut()
        .find(|e| e.id == 3)
        .unwrap()
        .x = 1720.0;
    let pre = m.visible_ids(0);
    m.tick();
    let post = m.visible_ids(0);
    for msg in &m.drain(0) {
        match msg {
            ServerMsg::Snapshot(s) => audit.apply_snapshot(&m.world(), &pre, &post, s).unwrap(),
            // G4 地面物品整表（空表首拍即达）——非帧即时面不进帧锚
            ServerMsg::GroundItems(_) => {}
            other => panic!("开局首帧应为关键帧：{other:?}"),
        }
    }
    assert!(!audit.known[&2].ghost, "此时东古树应是实见");

    // 撤出视野：建筑成影（单位直接 removed）
    m.world_mut()
        .entities
        .iter_mut()
        .find(|e| e.id == 3)
        .unwrap()
        .x = 320.0;
    let pre = m.visible_ids(0);
    m.tick();
    let post = m.visible_ids(0);
    for msg in &m.drain(0) {
        match msg {
            ServerMsg::Delta(d) => audit.apply_delta(&m.world(), &pre, &post, d).unwrap(),
            other => panic!("应有增量帧：{other:?}"),
        }
    }
    assert!(audit.known[&2].ghost, "走出视野后东古树应转为残影");

    // 雾中实况变化（模拟雾中被拆）：两种残影位取值的"新血量"记录做字节金丝雀
    m.world_mut()
        .entities
        .iter_mut()
        .find(|e| e.id == 2)
        .unwrap()
        .hp = 777;
    let record_of = |ghost: bool| -> Vec<u8> {
        let probe = ServerMsg::Snapshot(Snapshot {
            tick: 0,
            entities: vec![EntityState {
                id: 2,
                kind: w3proto::EntityKind::Ancient,
                team: 1,
                x: 1920,
                y: 1024,
                hp: 777,
                max_hp: 2000,
                mana: 0,
                max_mana: 0,
                ghost,
                illusion: false,
                action: Default::default(),
                facing: 255,
            }],
            events: vec![],
        })
        .encode();
        probe[7..7 + 30].to_vec()
    };
    let needles = [record_of(true), record_of(false)];
    // 40 tick：全场静止 + 残影冻结 → 理想情况一帧不发；发出来的帧逐条过审计
    for _ in 0..40 {
        let pre = m.visible_ids(0);
        m.tick();
        let post = m.visible_ids(0);
        for msg in &m.drain(0) {
            let bytes = msg.encode();
            for needle in &needles {
                assert!(
                    !bytes.windows(30).any(|w| w == needle.as_slice()),
                    "雾中实况（新血量记录）出现在下行里"
                );
            }
            match msg {
                ServerMsg::Snapshot(s) => audit.apply_snapshot(&m.world(), &pre, &post, s).unwrap(),
                ServerMsg::Delta(d) => audit.apply_delta(&m.world(), &pre, &post, d).unwrap(),
                _ => {}
            }
        }
    }
    assert_eq!(
        audit.known[&2].hp, 2000,
        "残影必须冻结在最后实见的血量上（若中途刷新，上面的审计已会报错）"
    );
}

/// 录像 = 命令流：逐 tick 记检查点后重放，每一 tick 的哈希都必须与线上一致。
/// 这是自有录像的根基，也是"文件格式"层面的验收（不只是内存里的 Vec 对得上）
#[test]
fn replay_reproduces_match_exactly() {
    let mut m = Match::new_3v3();
    m.set_hash_checkpoints(1); // 逐 tick 记账：任何一 tick 跑偏都藏不住
    for p in 0..6u8 {
        m.drain(p);
    }
    while m.world().winner.is_none() {
        assert!(m.world().tick < 40_000, "对局应在上限内结束");
        for (p, o) in bots::orders(&m, bots::Policy::Push, bots::Policy::Passive) {
            m.submit(p, &[o]);
        }
        m.tick();
    }
    let ticks = m.world().tick;
    let doc = m.replay_doc().expect("完整对局应能导出录像");
    let pb = doc.play().expect("逐 tick 重放必须完全一致");
    assert_eq!(pb.tick, ticks);
    assert_eq!(pb.final_hash, m.world().hash(), "终局哈希必须一致");
    assert_eq!(pb.winner, m.world().winner);
    assert_eq!(
        pb.checkpoints as u32,
        ticks + 1,
        "逐 tick 记账：1..=tick 各一个，外加 tick 0 的起点"
    );
}

/// 增量帧的线格式自洽：编码 → 解码 → 合并，与直接合并等价
#[test]
fn delta_wire_roundtrip_matches_in_memory() {
    let d = Delta {
        tick: 9,
        removed: vec![1],
        upsert: vec![EntityState {
            id: 2,
            kind: w3proto::EntityKind::Hero,
            team: 0,
            x: 1,
            y: 2,
            hp: 3,
            max_hp: 4,
            mana: 0,
            max_mana: 0,
            ghost: false,
            illusion: false,
            action: Default::default(),
            facing: 255,
        }],
        events: vec![],
    };
    let wire = ServerMsg::Delta(d.clone());
    let back = ServerMsg::decode(&wire.encode()).unwrap();
    assert_eq!(back, wire);

    let mut a = BTreeMap::new();
    let mut b = BTreeMap::new();
    d.apply_to(&mut a);
    if let ServerMsg::Delta(d2) = back {
        d2.apply_to(&mut b);
    }
    assert_eq!(a, b);
}
