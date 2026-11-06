use super::*;

#[test]
fn queued_attack_cannot_bypass_invulnerability_gained_before_execution() {
    let mut m = Match::new_3v3();
    let (hero, enemy) = (hero_of(0), hero_of(3));
    tp(&mut m, hero, 500.0, 500.0);
    tp(&mut m, enemy, 580.0, 500.0);
    assert!(m
        .submit(
            0,
            &[SO::Attack {
                unit: hero,
                target: enemy
            }]
        )
        .is_empty());
    let life = m.world().entity(enemy).unwrap().life();
    m.world_mut().set_invulnerable(enemy, true);
    m.tick();
    assert!(m.replay().is_empty());
    assert_eq!(m.world().entity(enemy).unwrap().life(), life);
    assert!(m.world().entity(hero).unwrap().attack.is_none());
    assert_eq!(
        m.take_apply_errors()
            .into_iter()
            .map(|(_, player, error)| (player, error))
            .collect::<Vec<_>>(),
        vec![(0, w3sim::ApplyError::NoSuchUnit)]
    );
}

#[test]
fn actor_probe_has_identical_wire_rejection_for_hidden_and_missing_ids() {
    let mut m = Match::new_3v3();
    let hidden = hero_of(3);
    let a = m.submit(0, &[SO::Stop { unit: hidden }]);
    let b = m.submit(0, &[SO::Stop { unit: u32::MAX }]);
    assert_eq!(a.len(), 1);
    assert_eq!(b.len(), 1);
    assert_eq!(a[0].code(), b[0].code());
    assert_eq!(
        ServerMsg::Rejected { code: a[0].code() }.encode(),
        ServerMsg::Rejected { code: b[0].code() }.encode()
    );
}

#[test]
fn queued_order_cannot_control_a_unit_after_ownership_transfer() {
    let mut m = Match::new_3v3();
    let hero = hero_of(0);
    assert!(m
        .submit(
            0,
            &[SO::Move {
                unit: hero,
                x: 500.0,
                y: 500.0
            }]
        )
        .is_empty());
    m.world_mut().set_owner(hero, 3);
    m.tick();
    assert!(m.replay().is_empty());
    assert_eq!(m.world().entity(hero).unwrap().goal, None);
}

#[test]
fn queued_attack_rechecks_visibility_and_unknown_casts_fail_closed() {
    let mut m = Match::new_3v3();
    let (hero, enemy) = (hero_of(0), hero_of(3));
    tp(&mut m, hero, 500.0, 500.0);
    tp(&mut m, enemy, 550.0, 500.0);
    assert!(m
        .submit(
            0,
            &[SO::Attack {
                unit: hero,
                target: enemy
            }]
        )
        .is_empty());
    tp(&mut m, enemy, 3500.0, 500.0);
    m.tick();
    assert!(m.replay().is_empty());
    assert!(m
        .submit(
            0,
            &[SO::Cast {
                unit: hero,
                ability: 123,
                level: 255,
                target: None,
                x: 500.0,
                y: 500.0
            }]
        )
        .is_empty());
    m.tick();
    assert!(m.replay().is_empty(), "无技能册的宿主不得默认授权施法");
}

#[test]
fn shop_stock_is_private_to_visible_clients_and_refreshes_after_reconnect() {
    struct Shops {
        shop: u32,
        stock: u8,
    }
    impl Pump for Shops {
        fn pump(&mut self, _: &Arc<Mutex<World>>) -> Vec<SimEvent> {
            self.stock -= 1;
            Vec::new()
        }
        fn shops(&mut self) -> Vec<w3proto::ShopCatalog> {
            vec![w3proto::ShopCatalog {
                shop: self.shop,
                entries: vec![w3proto::ShopEntry {
                    item: 123,
                    price: 90,
                    stock: self.stock,
                    max: 20,
                    name: String::new(),
                }],
            }]
        }
    }
    let mut world = World::new_single_lane_3v3();
    let west = world
        .entities
        .iter()
        .find(|e| e.owner == Some(0))
        .unwrap()
        .clone();
    let shop = world.spawn_script(15, west.x, west.y);
    let world = Arc::new(Mutex::new(world));
    let mut m = Match::new_scripted(Arc::clone(&world), Box::new(Shops { shop, stock: 20 }));
    let catalogs = |msgs: Vec<ServerMsg>| {
        msgs.into_iter()
            .filter_map(|m| match m {
                ServerMsg::ShopCatalog(c) => Some(c),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    m.tick();
    assert_eq!(catalogs(m.drain(0))[0].entries[0].stock, 19);
    assert!(catalogs(m.drain(5)).is_empty());
    world
        .lock()
        .unwrap()
        .entities
        .iter_mut()
        .find(|e| e.id == shop)
        .unwrap()
        .x = 3500.0;
    m.tick();
    assert!(
        catalogs(m.drain(0))[0].entries.is_empty(),
        "离开视野只清已知目录"
    );
    m.tick();
    assert!(catalogs(m.drain(0)).is_empty(), "雾内后续变化不下发");
    world
        .lock()
        .unwrap()
        .entities
        .iter_mut()
        .find(|e| e.id == shop)
        .unwrap()
        .x = west.x;
    m.tick();
    assert_eq!(catalogs(m.drain(0))[0].entries[0].stock, 16);
    m.reset_outbox(0);
    m.tick();
    assert_eq!(
        catalogs(m.drain(0))[0].entries[0].stock,
        15,
        "重连补全当前目录"
    );
}

#[test]
fn local_scoreboard_is_addressed_reconnectable_and_cleared_when_hidden() {
    struct Board {
        tick: u8,
    }
    impl Pump for Board {
        fn pump(&mut self, _: &Arc<Mutex<World>>) -> Vec<SimEvent> {
            self.tick += 1;
            Vec::new()
        }
        fn scoreboards(&mut self) -> Vec<(u8, w3proto::Scoreboard)> {
            if self.tick >= 4 {
                return Vec::new();
            }
            vec![(
                0,
                w3proto::Scoreboard {
                    title: "private".into(),
                    rows: 1,
                    cols: 1,
                    cells: vec![(0, 0, "hidden-enemy-detail".into())],
                },
            )]
        }
    }
    let world = Arc::new(Mutex::new(World::new_single_lane_3v3()));
    let mut m = Match::new_scripted(world, Box::new(Board { tick: 0 }));
    m.join_observer(12);
    let boards = |msgs: Vec<ServerMsg>| {
        msgs.into_iter()
            .filter_map(|m| {
                if let ServerMsg::Scoreboard(b) = m {
                    Some(b)
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
    };
    m.tick();
    assert_eq!(boards(m.drain(0))[0].title, "private");
    for player in [1, 5, 12] {
        assert!(boards(m.drain(player)).is_empty());
    }
    m.tick();
    assert!(boards(m.drain(0)).is_empty(), "同值抑制");
    m.reset_outbox(0);
    m.tick();
    assert_eq!(boards(m.drain(0))[0].title, "private", "重连补发");
    m.tick();
    assert!(boards(m.drain(0))[0].cells.is_empty(), "关闭本地板后清空");
    assert!(boards(m.drain(1)).is_empty());
}

// ------------------------------------------------- 控制器闸（2.6 组局刀）

/// 座位翻成 COMPUTER（AI 接管）后该玩家命令整批拒——新码
/// `NotUserControlled`，与「不在对局」分码：玩家还在局里（观察/重连
/// 合法），只是这个座位不再受真人指挥；交还 USER 即恢复受理
#[test]
fn computer_controlled_seat_rejects_whole_batch() {
    let mut m = Match::new_3v3();
    let hero = hero_of(0);
    assert!(m.submit(0, &[SO::Stop { unit: hero }]).is_empty());
    // AI 接管（MAP_CONTROL_COMPUTER = 1，common.j 码表）
    m.set_player_control(0, 1);
    assert_eq!(m.player_control(0), 1);
    let rejects = m.submit(0, &[SO::Stop { unit: hero }, SO::Stop { unit: hero }]);
    assert_eq!(rejects, vec![Reject::NotUserControlled(0)], "整批一条拒因");
    assert_eq!(
        rejects[0].code(),
        w3proto::RejectCode::NotUserControlled,
        "线上新码（tag 12）"
    );
    // 交还真人：恢复受理（接管是可逆的——player_control 回 USER）
    m.set_player_control(0, 0);
    assert_eq!(m.player_control(0), 0);
    assert!(m.submit(0, &[SO::Stop { unit: hero }]).is_empty());
}

/// 控制器闸不推进 seq：被接管期间到达的包被拒后，交还真人的原号重发
/// 即可受理——闸放在 `last_seq` 推进前，否则接管期流量会让交还后的
/// 首令被误判 StaleSeq
#[test]
fn controller_gate_does_not_advance_seq() {
    let mut m = Match::new_3v3();
    let hero = hero_of(0);
    assert!(m.submit_seq(0, 7, &[SO::Stop { unit: hero }]).is_empty());
    m.set_player_control(0, 1);
    assert_eq!(
        m.submit_seq(0, 8, &[SO::Stop { unit: hero }]),
        vec![Reject::NotUserControlled(0)]
    );
    m.set_player_control(0, 0);
    // seq 8 没被吞——交还后不要求跳号
    assert!(m.submit_seq(0, 8, &[SO::Stop { unit: hero }]).is_empty());
}

/// 泵翻转回灌（AI 接管刀）：`controller_flips` 在 tick 入账——本拍之后
/// 的提交按新控制器闸判（COMPUTER 整批拒、回 USER 复通）；199 的
/// `NotUserControlled` 闸自此有了泵侧触发源（此前只有手工 set）
#[test]
fn pump_controller_flips_take_effect_across_tick_boundary() {
    struct Takeover {
        rounds: Vec<Vec<(PlayerId, i32)>>,
    }
    impl Pump for Takeover {
        fn pump(&mut self, _: &Arc<Mutex<World>>) -> Vec<SimEvent> {
            Vec::new()
        }
        fn controller_flips(&mut self) -> Vec<(PlayerId, i32)> {
            if self.rounds.is_empty() {
                Vec::new()
            } else {
                self.rounds.remove(0)
            }
        }
    }
    let world = World::new_single_lane_3v3();
    let hero = world
        .entities
        .iter()
        .find(|e| e.owner == Some(0))
        .unwrap()
        .id;
    let mut m = Match::new_scripted(
        Arc::new(Mutex::new(world)),
        Box::new(Takeover {
            rounds: vec![vec![(0, 1)], vec![(0, 0)]],
        }),
    );
    assert!(m.submit(0, &[SO::Stop { unit: hero }]).is_empty());
    m.tick(); // 拍 1：泵报 (0, COMPUTER)——AI 接管入账
    assert_eq!(m.player_control(0), 1);
    assert_eq!(
        m.submit(0, &[SO::Stop { unit: hero }]),
        vec![Reject::NotUserControlled(0)],
        "接管后整批拒"
    );
    m.tick(); // 拍 2：泵报 (0, USER)——交还
    assert_eq!(m.player_control(0), 0);
    assert!(
        m.submit(0, &[SO::Stop { unit: hero }]).is_empty(),
        "交还后复通"
    );
}

/// 控制器翻转在泵阶段入账，因此本拍开始前已经受理的命令仍按旧控制器
/// 生效；翻转只影响下一拍提交的命令。这样可以避免同一 tick 内“先入队的
/// 真人命令”因脚本稍后接管而出现非确定性丢失。
#[test]
fn pending_order_finishes_before_same_tick_controller_flip() {
    struct Takeover {
        flipped: bool,
    }
    impl Pump for Takeover {
        fn pump(&mut self, _: &Arc<Mutex<World>>) -> Vec<SimEvent> {
            self.flipped = true;
            Vec::new()
        }
        fn controller_flips(&mut self) -> Vec<(PlayerId, i32)> {
            if self.flipped {
                self.flipped = false;
                vec![(0, 1)]
            } else {
                Vec::new()
            }
        }
    }
    let world = World::new_single_lane_3v3();
    let hero = world
        .entities
        .iter()
        .find(|e| e.owner == Some(0))
        .unwrap()
        .id;
    let mut m = Match::new_scripted(
        Arc::new(Mutex::new(world)),
        Box::new(Takeover { flipped: false }),
    );
    assert!(m.submit_seq(0, 1, &[SO::Stop { unit: hero }]).is_empty());
    m.tick();
    assert_eq!(m.player_control(0), 1);
    assert_eq!(m.replay().len(), 1, "翻转发生前已入队命令应完成");
    assert_eq!(
        m.submit_seq(0, 2, &[SO::Stop { unit: hero }]),
        vec![Reject::NotUserControlled(0)]
    );
}
