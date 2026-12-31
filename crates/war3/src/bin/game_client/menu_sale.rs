#[test]
fn dota_menu_sale_from_cursor() {
    use super::super::cmd_sale::submit;
    use war3::frame_driver::FrameInput;
    use war3::game_hud::cmdbar_cards::CardCell;
    use war3::game_hud::resources::player_state_read;
    use war3::jass::slot_kind;
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};
    use war3::script_runtime::tick_exec::{PurchaseOutcome, PurchasePrices};
    use war3::world_entry::{project_world_to_screen, unit_cost_from_table, PICK_RADIUS_PX};
    for (local_slot, faction, menu, formal) in [
        (1, "Sentinel", true, false),
        (7, "Scourge", true, false),
        (1, "Sentinel", true, true),
        (1, "Sentinel", false, true),
    ] {
        let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
        let root = corpus.join("WarcraftIIIFrozenThrone");
        let map = corpus.join("DotA v6.83d.w3x");
        if let Some(missing) = install_root_missing(&root)
            .or_else(|| (!map.is_file()).then(|| map.display().to_string()))
        {
            assert!(
                std::env::var_os("WAR3_REQUIRE_DOTA_CORPUS").as_deref()
                    != Some(std::ffi::OsStr::new("1")),
                "missing DotA corpus: {}",
                missing
            );
            eprintln!("skip-with-reason: missing {missing}");
            return;
        }
        assert_dota_identity(&map);
        let handoff = menu.then(|| PlayHandoff {
            request: PlayRequest {
                map_path: map.clone(),
                flags: PLAY_REQUEST_GATE_BIT,
                game_type_flags: 0,
            },
            adv_flags: 0,
            multiplayer: false,
        });
        let args = Args { local_slot, ..Args::default() };
        let path = map.to_str().unwrap();
        let mut launch = if formal {
            launch_world(&args, &root, path, handoff, true)
        } else {
            launch_without_local_session(&args, &root, path, handoff, true)
        }
        .expect("DotA world assembly");
        if formal {
            for ts in [0, 25, 50] {
                let waiting = launch.driver.push_frame(FrameInput::tick(ts));
                assert_eq!(waiting.game_state, war3::netsession::state::STATE_3);
                assert_eq!(waiting.game_ms, 0);
            }
            let core = &launch.driver.chain_mut().script_exec_mut().unwrap().core;
            assert_eq!(core.timer_domain.families[0].now_040, 0.0);
            assert_eq!(core.timer_domain.last_refresh_048[0], None);
            complete_custom_loading(&mut launch);
            let ready = launch.driver.push_frame(FrameInput::tick(75));
            assert_eq!(ready.game_state, war3::netsession::state::PLAYING);
            assert_eq!(ready.game_ms, 0);
        }
        if formal {
            let core = &launch.driver.chain_mut().script_exec_mut().unwrap().core;
            assert_eq!(core.player_state(1, 1), Some(43_750));
            assert_eq!(core.player_state(1, 2), Some(0));
            assert_eq!(core.player_state(2, 1), None);
            assert_eq!(core.player_state(7, 1), None);
        }
        let chain = launch.driver.chain_mut();
        let height = launch.geoset_face.as_ref().unwrap().ground_z.clone();
        chain.set_camera_ground_z(height.clone());
        chain.camera_step_dt(0.0);
        let m = super::super::game_camera::from_state(chain.camera_state().unwrap(), 800., 600.)
            .view_proj;
        // The shared card sweep requires a blank selection before the first pick.
        chain.clear_selection();
        let opening = chain.world_state();
        super::super::command_card::check_tavern_cards(&mut launch, &m, &opening);
        // Headless frame sample, using the default host clock.
        for input in war3::frame_driver::fixed_cadence(100, 50, 199) {
            launch.driver.push_frame(input);
        }
        let frames = launch.driver.reports();
        let game_ms = frames.last().unwrap().game_ms;
        if formal {
            assert_eq!(
                frames.last().unwrap().game_state,
                war3::netsession::state::PLAYING
            );
            assert!(game_ms > 0);
        }
        eprintln!(
            "frames={} blocked={} game_ms={} phase={:?}",
            frames.len(),
            frames.iter().filter(|r| r.blocked.is_some()).count(),
            game_ms,
            frames.last().unwrap().chain_phase_after
        );
        let chain = launch.driver.chain_mut();
        if formal {
            let timer = &chain.script_exec_mut().unwrap().core.timer_domain;
            let expected = game_ms as f32 / 1000.0;
            assert_eq!(timer.last_refresh_048[0], Some(expected));
            assert!((timer.families[0].now_040 - expected).abs() < 0.005);
        }
        let hud = &mut launch.hud;
        let mut taverns =
            include_str!("../../../../../evidence/summaries/e0323-opening-camera-a.txt")
                .lines()
                .filter(|line| {
                    line.starts_with("NEUTRAL ")
                        && line.contains("sellunits=Sellunits=")
                        && line.contains(faction)
                })
                .map(|line| line.split_whitespace().nth(1).unwrap());
        let tavern = taverns.next().unwrap();
        let other = taverns.next().unwrap();
        assert_ne!(tavern, other);
        let shop = opening
            .script_units
            .units
            .iter()
            .find(|u| u.obj_id == tavern.as_bytes())
            .unwrap();
        let vp = [800., 600.];
        let camera = super::super::game_camera::from_state(
            chain.camera_state().unwrap(),
            vp[0],
            vp[1],
        );
        let client_cursor = project_world_to_screen(
            &camera.client_view_proj(),
            vp,
            [shop.x, shop.y, height(shop.x, shop.y)],
        )
        .unwrap()
        .map(f32::round);
        let cursor = camera.local_cursor(client_cursor).unwrap();
        let picked = chain
            .pick_script_unit_at(cursor, &camera.view_proj, camera.size(), PICK_RADIUS_PX)
            .unwrap();
        assert!(chain.select_entity(picked));
        let selected = chain.world_state();
        hud.apply_world(&selected, chain.prelude().map(|p| &p.entities));
        let (_, plan) = super::super::command_card::bind(hud, chain, &selected);
        let [a, b, c, d] = hud.command_button_bounds()[0].unwrap();
        let cell = hud.command_button_at([(a + c) / 2., (b + d) / 2.]).unwrap();
        let ctx = hud.asset_context();
        let button = [
            (a + c) / 2. * vp[0] / ctx.width as f32,
            (b + d) / 2. * vp[1] / ctx.height as f32,
        ];
        eprintln!("seller={tavern} client_cursor={client_cursor:?} button={button:?}");
        let view = hud.selection_view().unwrap();
        let seller = view.entity.unwrap();
        assert_eq!(seller, shop.entity);
        let record = view.command_bindings[cell].unwrap() as i32;
        assert!(plan.iter().any(|(bound_cell, entry)| {
            *bound_cell == cell
                && matches!(
                    entry,
                    war3::game_hud::cmdbar_cards::CardCell::Sell { unit_id, .. }
                        if *unit_id == record as u32
                )
        }));
        let (gold, lumber) = unit_cost_from_table(
            chain.txt_tables(),
            std::str::from_utf8(&record.to_be_bytes()).unwrap(),
        );
        assert!(gold > 0);
        let id = String::from_utf8(record.to_be_bytes().to_vec()).unwrap();
        let tips = launch.cmd_data.as_ref().expect("menu tooltip data");
        let tip = super::super::cmd_tooltip::build_tip_frame(tips, &id).unwrap();
        assert_eq!((tip.gold, tip.lumber), (gold, lumber));
        assert!(!tip.text.name.is_empty());
        if let Some(key) = tip.text.hotkey {
            assert!(tips.hotkey_matches(&id, key));
        }
        eprintln!(
            "id={id} stock_max={:?} hotkey={:?}",
            tip.stock_max, tip.text.hotkey
        );
        let slot = local_slot;
        let core = &mut chain.script_exec_mut().unwrap().core;
        assert_eq!(core.map_host().local_slot, Some(slot));
        eprintln!(
            "slot={slot} gold10={:?} lumber10={:?} cost={gold}/{lumber}",
            core.player_state(slot, 1),
            core.player_state(slot, 2)
        );
        let opening_gold = player_state_read(core.player_state(slot, 1).unwrap_or(0), 1);
        let opening_lumber = player_state_read(core.player_state(slot, 2).unwrap_or(0), 2);
        let int = |value| Slot {
            kind: slot_kind::INTEGER,
            value,
        };
        let player = core.try_call("Player", &[int(slot)]).unwrap();
        // Submit against untouched balances before testing controlled cases.
        let mut balances = vec![(opening_gold, opening_lumber)];
        if formal {
            assert!(opening_gold >= gold && opening_lumber >= lumber);
        } else {
            balances.extend([(gold - 1, lumber), (gold, lumber)]);
        }
        for (index, (amount, wood)) in balances.into_iter().enumerate() {
            if index != 0 {
                let core = &mut chain.script_exec_mut().unwrap().core;
                for (state, value) in [(1, amount), (2, wood)] {
                    core.try_call("SetPlayerState", &[player, int(state), int(value)])
                        .unwrap();
                }
            }
            if amount >= gold && wood >= lumber {
                // Change the pick before the next HUD bind, with enough gold for a real sale.
                let second = opening
                    .script_units
                    .units
                    .iter()
                    .find(|u| u.obj_id == other.as_bytes())
                    .unwrap();
                let pos = project_world_to_screen(
                    &m,
                    vp,
                    [second.x, second.y, height(second.x, second.y)],
                )
                .unwrap()
                .map(f32::round);
                let next = chain
                    .pick_script_unit_at(pos, &m, vp, PICK_RADIUS_PX)
                    .unwrap();
                assert_ne!(next, seller);
                assert!(chain.select_entity(next));
                assert!(submit(chain, &plan, cell, record as u32, seller).is_none());
                let back = chain
                    .pick_script_unit_at(cursor, &camera.view_proj, camera.size(), PICK_RADIUS_PX)
                    .unwrap();
                assert!(chain.select_entity(back));
                assert!(submit(chain, &[], cell, record as u32, seller).is_none());
                let other_record = view
                    .command_bindings
                    .iter()
                    .flatten()
                    .find(|&&id| id != record as u32)
                    .unwrap();
                assert!(submit(chain, &plan, cell, *other_record, seller).is_none());
                let other_cell = plan
                    .iter()
                    .find(|(bound_cell, _)| *bound_cell != cell)
                    .map(|(bound_cell, _)| *bound_cell)
                    .unwrap();
                assert!(submit(chain, &plan, other_cell, record as u32, seller).is_none());
                assert_eq!(
                    chain.world_state().script_units.units.len(),
                    selected.script_units.units.len()
                );
                assert_eq!(
                    chain.script_exec_mut().unwrap().core.player_state(slot, 1),
                    Some(amount * 10)
                );
            }
            let report = submit(chain, &plan, cell, record as u32, seller).unwrap();
            if amount < gold || wood < lumber {
                assert_eq!(report.sold, 0);
                assert_eq!(
                    chain.world_state().script_units.units.len(),
                    selected.script_units.units.len()
                );
                assert_eq!(report.gate_code, if amount < gold { 8 } else { 9 });
                assert!(report.emission.is_none() && report.charged.is_none());
                continue;
            }
            assert_eq!(report.outcome, PurchaseOutcome::Completed);
            assert_eq!(report.charged, Some(PurchasePrices { gold, lumber }));
            let event = report.emission.unwrap();
            assert_eq!(event.unit, report.sold);
            eprintln!(
                "slot={slot} dispatch={:?} actions={:?}",
                event.key.dispatched, event.key.action_runs
            );
            assert_eq!(event.key.dispatched.len(), 3);
            assert_eq!(event.key.action_runs.len(), 1);
            assert!(event.key.action_runs[0].1.is_ok());
            let registered_hero = chain
                .script_exec_mut()
                .unwrap()
                .global("K1")
                .and_then(|global| global.array.as_ref())
                .and_then(|heroes| heroes.get(slot as usize))
                .copied();
            assert_eq!(registered_hero, Some(report.sold));
            let landed = chain.world_state();
            let hero = landed
                .script_units
                .units
                .iter()
                .find(|hero| hero.handle == report.sold)
                .unwrap();
            let hero_entity = hero.entity;
            assert_eq!(landed.selection, vec![hero_entity]);
            assert_eq!(
                chain.camera_state().unwrap().target_pos[..2],
                [hero.x, hero.y]
            );
            assert!(submit(chain, &plan, cell, record as u32, seller).is_none());

            let frame = launch.driver.push_frame(FrameInput::tick(10_050));
            assert!(frame.blocked.is_none());
            let chain = launch.driver.chain_mut();
            let after = chain.world_state();
            assert_eq!(after.selection, vec![hero_entity]);
            let hero = after
                .script_units
                .units
                .iter()
                .find(|u| u.handle == report.sold)
                .expect("sold unit in world");
            assert_eq!((hero.owner, hero.obj_id), (slot, record.to_be_bytes()));
            let core = &chain.script_exec_mut().unwrap().core;
            // The map's QP1 awards 175 gold when J2 is set and S0[slot] is false.
            let pick_gold = 175;
            assert_eq!(
                core.player_state(slot, 1),
                Some((amount - gold + pick_gold) * 10)
            );
            assert_eq!(core.player_state(slot, 2), Some((wood - lumber) * 10));
            let scene = launch.world_scene.as_mut().unwrap();
            scene.update_script_units(&after.script_units, |path| hud.read_texture_bytes(path));
            eprintln!(
                "hero={:?} xy={:?} selection={:?} instance={:?}",
                hero.entity,
                (hero.x, hero.y),
                after.selection,
                scene.instance_of(hero.entity)
            );
            assert!(scene
                .draw_instances()
                .any(|(i, _, _)| scene.instances()[i].entity == hero.entity));
            hud.apply_world(&after, chain.prelude().map(|p| &p.entities));
            let (_, hero_plan) = super::super::command_card::bind(hud, chain, &after);
            assert_eq!(
                hud.selection_view().and_then(|v| v.entity),
                Some(hero_entity)
            );
            assert!(hero_plan
                .iter()
                .all(|(_, entry)| !matches!(entry, CardCell::Sell { .. })));
            if formal {
                use war3::world_runtime::unit_orders::{ORDER_ATTACK, ORDER_HOLD, ORDER_MOVE, ORDER_STOP};
                for (cell, order, key, icon) in [
                    (0, ORDER_MOVE, b'M', "BTNMove.blp"),
                    (1, ORDER_STOP, b'S', "BTNStop.blp"),
                    (2, ORDER_HOLD, b'H', "BTNHoldPosition.blp"),
                    (3, ORDER_ATTACK, b'A', "BTNAttack.blp"),
                ] {
                    let [left, top, right, bottom] = hud.command_button_bounds()[cell].unwrap();
                    let center = [(left + right) * 0.5, (top + bottom) * 0.5];
                    assert_eq!(hud.command_button_at(center), Some(cell));
                    let (_, entry) = hero_plan.iter().find(|(slot, _)| *slot == cell).unwrap();
                    let CardCell::Builtin { name, order_id, .. } = entry else {
                        panic!("expected built-in command at {cell}");
                    };
                    assert_eq!(*order_id, order);
                    assert_eq!(entry.hotkey(), Some(key));
                    let tip = super::super::cmd_tooltip::build_builtin_tip_frame(tips, name)
                        .expect("installed command tooltip");
                    assert_eq!(tip.text.hotkey, Some(char::from(key)));
                    assert_eq!((tip.gold, tip.lumber, tip.food), (0, 0, 0));
                    assert!(!tip.text.tip.is_empty() && !tip.text.ubertip.is_empty());
                    let path = entry.art().expect("built-in command resolved through skin");
                    assert!(path.ends_with(icon), "resolved path: {path}");
                    assert!(!hud.read_texture_bytes(path).unwrap().is_empty());
                }
                assert_purchased_hero_can_move_and_stop(
                    &mut launch.driver,
                    hero_entity,
                    hero_plan[0].1.record(),
                    hero_plan[1].1.record(),
                    hero_plan[2].1.record(),
                    hero_plan[3].1.record(),
                );
                assert_purchased_hero_can_attack_target(
                    &mut launch.driver,
                    hero_entity,
                    height.as_ref(),
                    hero_plan[1].1.record(),
                );
                break;
            }
            // 换到同阵营第二座酒馆并重新绑定，再用该馆实际价格验证一次购买。
            let other_shop = opening
                .script_units
                .units
                .iter()
                .find(|u| u.obj_id == other.as_bytes())
                .unwrap();
            let other_cursor = project_world_to_screen(
                &m,
                vp,
                [
                    other_shop.x,
                    other_shop.y,
                    height(other_shop.x, other_shop.y),
                ],
            )
            .unwrap()
            .map(f32::round);
            let picked_other = chain
                .pick_script_unit_at(other_cursor, &m, vp, PICK_RADIUS_PX)
                .unwrap();
            assert_eq!(picked_other, other_shop.entity);
            assert!(chain.select_entity(picked_other));
            let switched = chain.world_state();
            hud.apply_world(&switched, chain.prelude().map(|p| &p.entities));
            let (switched_bound, switched_plan) =
                super::super::command_card::bind(hud, chain, &switched);
            assert!(switched_bound > 0);
            let [a2, b2, c2, d2] = hud.command_button_bounds()[0].unwrap();
            let cell2 = hud
                .command_button_at([(a2 + c2) / 2., (b2 + d2) / 2.])
                .unwrap();
            let switched_view = hud.selection_view().unwrap();
            assert_eq!(switched_view.entity, Some(other_shop.entity));
            let record2 = switched_view.command_bindings[cell2].unwrap() as i32;
            assert_ne!(record2, record, "second tavern binds its own table");
            assert!(switched_plan.iter().any(|(bound_cell, entry)| {
                *bound_cell == cell2
                    && matches!(
                        entry,
                        war3::game_hud::cmdbar_cards::CardCell::Sell { unit_id, .. }
                            if *unit_id == record2 as u32
                    )
            }));
            let id2 = String::from_utf8(record2.to_be_bytes().to_vec()).unwrap();
            let (gold2, lumber2) = unit_cost_from_table(chain.txt_tables(), &id2);
            assert!(gold2 > 0);
            let tip2 = super::super::cmd_tooltip::build_tip_frame(tips, &id2).unwrap();
            assert_eq!((tip2.gold, tip2.lumber), (gold2, lumber2));
            assert!(!tip2.text.name.is_empty());
            for (state, value) in [(1, gold2), (2, lumber2)] {
                chain
                    .script_exec_mut()
                    .unwrap()
                    .core
                    .try_call("SetPlayerState", &[player, int(state), int(value)])
                    .unwrap();
            }
            let report2 = submit(
                chain,
                &switched_plan,
                cell2,
                record2 as u32,
                other_shop.entity,
            )
            .unwrap();
            assert_eq!(report2.outcome, PurchaseOutcome::Completed);
            assert_eq!(
                report2.charged,
                Some(PurchasePrices {
                    gold: gold2,
                    lumber: lumber2
                })
            );
            let after2 = chain.world_state();
            assert_eq!(
                after2.script_units.units.len(),
                after.script_units.units.len() + 1
            );
            let hero2 = after2
                .script_units
                .units
                .iter()
                .find(|u| u.handle == report2.sold)
                .expect("second tavern hero in world");
            assert_eq!((hero2.owner, hero2.obj_id), (slot, record2.to_be_bytes()));
            assert_eq!(after2.selection, vec![hero2.entity]);
            assert_eq!(
                chain.script_exec_mut().unwrap().core.player_state(slot, 1),
                Some(pick_gold * 10)
            );
            let scene = launch.world_scene.as_mut().unwrap();
            scene.update_script_units(&after2.script_units, |path| hud.read_texture_bytes(path));
            assert!(scene
                .draw_instances()
                .any(|(i, _, _)| scene.instances()[i].entity == hero2.entity));
            eprintln!(
                "switch slot={slot} faction={faction} tavern={tavern}->{other} hero={:?} xy={:?}",
                hero2.entity,
                (hero2.x, hero2.y)
            );
            break;
        }
    }
}

fn assert_purchased_hero_can_move_and_stop(
    driver: &mut war3::frame_driver::FrameDriver<ClientHost>,
    hero: war3::world_entities::EntityId,
    move_order: u32,
    stop_order: u32,
    hold_order: u32,
    attack_order: u32,
) {
    use super::super::frame_run::{push_frame_audited, Tally};
    use war3::frame_driver::FrameInput;
    use war3::netcmd::{DispatchEvent, SendGateReadings};
    use war3::world_order::UnitOrder;

    let chain = driver.chain_mut();
    let unit = hero.get();
    let from = chain.unit_position(unit).expect("hero position");
    let target = [[256., 0.], [-256., 0.], [0., 256.], [0., -256.]]
        .into_iter()
        .map(|[x, y]| [from[0] + x, from[1] + y])
        .find(|&point| chain.unit_pathing_cell_passable(unit, point) == Some(true))
        .expect("walkable point near hero spawn");
    let before = chain.command_chain().journal().len();
    chain
        .submit_unit_order(
            UnitOrder::point_order(move_order, target[0], target[1]),
            &SendGateReadings::OPEN,
        )
        .unwrap();
    let mut tally = Tally::default();
    for ts in (10_075..=10_300).step_by(25) {
        push_frame_audited(driver, FrameInput::tick(ts), &mut tally);
    }
    let chain = driver.chain();
    let [batch] = &chain.command_chain().journal()[before..] else {
        panic!("one submitted move batch expected");
    };
    assert!(matches!(batch.events.as_slice(), [DispatchEvent::Fired(event)] if event.sender == 1 && event.subcode == 0x11), "{:?}", batch.events);
    assert_eq!(chain.unit_commands_ref().order_of(unit).unwrap().point, Some(target));
    let to = chain.unit_position(unit).unwrap();
    let distance = |[x, y]: [f32; 2]| (x - target[0]).hypot(y - target[1]);
    assert!(distance(to) > 30., "move target already reached: {to:?}");
    assert!(distance(to) < distance(from), "hero stayed at {to:?}, target={target:?}");
    eprintln!("DOTA-HERO-MOVE from={from:?} to={to:?} target={target:?}");

    for (order_id, start) in [(stop_order, 10_325), (hold_order, 11_075)] {
        if order_id == hold_order {
            driver.chain_mut().submit_unit_order(
                UnitOrder::point_order(move_order, target[0], target[1]),
                &SendGateReadings::OPEN,
            ).unwrap();
            for ts in (10_825..start).step_by(25) {
                push_frame_audited(driver, FrameInput::tick(ts), &mut tally);
            }
        }
        let chain = driver.chain_mut();
        let before = chain.command_chain().journal().len();
        chain.submit_unit_order(
            UnitOrder::Basic { a: 0, b: order_id, c: 0, d: 0 },
            &SendGateReadings::OPEN,
        ).unwrap();
        for ts in (start..=start + 225).step_by(25) {
            push_frame_audited(driver, FrameInput::tick(ts), &mut tally);
        }
        let chain = driver.chain();
        let [batch] = &chain.command_chain().journal()[before..] else {
            panic!("one submitted immediate order batch expected");
        };
        assert!(matches!(batch.events.as_slice(), [DispatchEvent::Fired(event)] if event.sender == 1 && event.subcode == 0x10));
        let stopped = chain.unit_position(unit).unwrap();
        assert!(distance(stopped) > 30., "order {order_id:#x} arrived at destination");
        for ts in (start + 250..=start + 475).step_by(25) {
            push_frame_audited(driver, FrameInput::tick(ts), &mut tally);
            assert_eq!(driver.chain().unit_position(unit), Some(stopped));
        }
        eprintln!("DOTA-HERO-STOP order={order_id:#x} at={stopped:?}");
    }

    let chain = driver.chain_mut();
    let from = chain.unit_position(unit).unwrap();
    chain.submit_unit_order(
        UnitOrder::point_order(attack_order, target[0], target[1]),
        &SendGateReadings::OPEN,
    ).unwrap();
    for ts in (11_575..=11_800).step_by(25) {
        push_frame_audited(driver, FrameInput::tick(ts), &mut tally);
    }
    let chain = driver.chain();
    let order = chain.unit_commands_ref().order_of(unit).unwrap();
    assert_eq!((order.current_id, order.point), (attack_order, Some(target)));
    let to = chain.unit_position(unit).unwrap();
    assert!(distance(to) < distance(from), "attack movement {from:?} → {to:?}");
    eprintln!("DOTA-HERO-ATTACK-MOVE from={from:?} to={to:?} target={target:?}");
}

fn assert_purchased_hero_can_attack_target(
    driver: &mut war3::frame_driver::FrameDriver<ClientHost>,
    hero: war3::world_entities::EntityId,
    height: &dyn Fn(f32, f32) -> f32,
    stop_order: u32,
) {
    use super::super::frame_run::{push_frame_audited, Tally};
    use war3::frame_driver::FrameInput;
    use war3::jass::slot_kind;
    use war3::netcmd::SendGateReadings;
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};
    use war3::world_entry::{project_world_to_screen, PICK_RADIUS_PX};
    use war3::world_order::UnitOrder;

    let chain = driver.chain_mut();
    let from = chain.unit_position(hero.get()).unwrap();
    let target = [[600., 0.], [-600., 0.], [0., 600.], [0., -600.]]
        .into_iter()
        .map(|[x, y]| [from[0] + x, from[1] + y])
        .find(|&point| chain.unit_pathing_cell_passable(hero.get(), point) == Some(true))
        .expect("walkable target point outside weapon range");
    let slot = |kind, value| Slot { kind, value };
    let real = |value: f32| slot(slot_kind::REAL, value.to_bits() as i32);
    let core = &mut chain.script_exec_mut().unwrap().core;
    let enemy = core.try_call("Player", &[slot(slot_kind::INTEGER, 6)]).unwrap();
    let handle = core.try_call("CreateUnit", &[
        enemy,
        slot(slot_kind::INTEGER, i32::from_be_bytes(*b"u001")),
        real(target[0]),
        real(target[1]),
        real(0.0),
    ]).unwrap().value;
    assert!(chain.camera_pan_to(target[0], target[1]));
    assert!(chain.camera_step_dt(1.0));
    driver.push_frame(FrameInput::tick(11_825));

    let chain = driver.chain_mut();
    let world = chain.world_state();
    let enemy = world.script_units.units.iter()
        .find(|unit| unit.handle == handle).expect("enemy world entity");
    let camera = super::super::game_camera::from_state(chain.camera_state().unwrap(), 800., 600.);
    let cursor = project_world_to_screen(
        &camera.view_proj, camera.size(), [enemy.x, enemy.y, height(enemy.x, enemy.y)],
    ).expect("enemy in view").map(f32::round);
    let picked = chain.pick_script_unit_at(
        cursor, &camera.view_proj, camera.size(), PICK_RADIUS_PX,
    ).expect("enemy clicked");
    assert_eq!(picked, enemy.entity);
    assert_eq!(chain.world_state().selection, vec![hero]);
    assert_eq!(chain.issue_local_attack_target(picked), 1);
    for ts in (11_850..=12_125).step_by(25) {
        driver.push_frame(FrameInput::tick(ts));
    }
    let chain = driver.chain_mut();
    let after = chain.unit_position(hero.get()).unwrap();
    let distance = |[x, y]: [f32; 2]| (x - enemy.x).hypot(y - enemy.y);
    assert!(distance(after) < distance(from));
    let hero_handle = world.script_units.units.iter()
        .find(|unit| unit.entity == hero).unwrap().handle;
    let core = &chain.script_exec_mut().unwrap().core;
    assert_eq!(core.units()[&hero_handle].target_orders.last(),
        Some(&(0xd000f, handle, true)));
    chain.submit_unit_order(
        UnitOrder::Basic { a: 0, b: stop_order, c: 0, d: 0 }, &SendGateReadings::OPEN,
    ).unwrap();
    let mut tally = Tally::default();
    for ts in (12_150..=12_375).step_by(25) {
        push_frame_audited(driver, FrameInput::tick(ts), &mut tally);
    }
    let stopped = driver.chain().unit_position(hero.get()).unwrap();
    assert!(distance(stopped) > 350.);
    for ts in (12_400..=12_675).step_by(25) {
        push_frame_audited(driver, FrameInput::tick(ts), &mut tally);
        assert_eq!(driver.chain().unit_position(hero.get()), Some(stopped));
    }
    eprintln!("DOTA-HERO-ATTACK-TARGET target={handle} from={from:?} to={after:?} stop={stopped:?}");
}
