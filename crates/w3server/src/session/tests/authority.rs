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
