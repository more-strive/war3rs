#[test]
fn dota_menu_sale_from_cursor() {
    use super::super::cmd_sale::submit;
    use war3::game_hud::resources::player_state_read;
    use war3::jass::slot_kind;
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};
    use war3::script_runtime::tick_exec::PurchaseOutcome;
    use war3::world_entry::{project_world_to_screen, unit_cost_from_table, PICK_RADIUS_PX};
    for (local_slot, faction) in [(1, "Sentinel"), (7, "Scourge")] {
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
        let map_hash = sha256_file(&map).unwrap();
        assert_eq!(
            map_hash,
            "f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c"
        );
        let handoff = PlayHandoff {
            request: PlayRequest {
                map_path: map.clone(),
                flags: PLAY_REQUEST_GATE_BIT,
                game_type_flags: 0,
            },
            adv_flags: 0,
            multiplayer: false,
        };
        // 走 phase::advance_menu 真正消费的逐步入口，避免同步包装补装数据掩盖漏接。
        let mut stepper = WorldAssemblyStepper::new(
            Args {
                local_slot,
                ..Args::default()
            },
            root,
            map.to_str().unwrap().to_owned(),
            Some(handoff),
            true,
        );
        let mut launch = loop {
            if let WorldAssemblyStep::Ready(world) = stepper.step().expect("menu Play") {
                break world;
            }
        };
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
        for input in war3::frame_driver::fixed_cadence(0, 50, 201) {
            launch.driver.push_frame(input);
        }
        let frames = launch.driver.reports();
        eprintln!(
            "frames={} blocked={} game_ms={} phase={:?}",
            frames.len(),
            frames.iter().filter(|r| r.blocked.is_some()).count(),
            frames.last().unwrap().game_ms,
            frames.last().unwrap().chain_phase_after
        );
        let chain = launch.driver.chain_mut();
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
        let cursor = project_world_to_screen(&m, vp, [shop.x, shop.y, height(shop.x, shop.y)])
            .unwrap()
            .map(f32::round);
        let picked = chain
            .pick_script_unit_at(cursor, &m, vp, PICK_RADIUS_PX)
            .unwrap();
        assert!(chain.select_entity(picked));
        let selected = chain.world_state();
        hud.apply_world(&selected, chain.prelude().map(|p| &p.entities));
        let (_, plan) = super::super::command_card::bind(hud, chain, &selected);
        let [a, b, c, d] = hud.command_button_bounds()[0].unwrap();
        let cell = hud.command_button_at([(a + c) / 2., (b + d) / 2.]).unwrap();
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
        for (index, (amount, wood)) in [
            (opening_gold, opening_lumber),
            (gold - 1, lumber),
            (gold, lumber),
        ]
        .into_iter()
        .enumerate()
        {
            if index != 0 {
                let core = &mut chain.script_exec_mut().unwrap().core;
                for (state, value) in [(1, amount), (2, lumber)] {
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
                    .pick_script_unit_at(cursor, &m, vp, PICK_RADIUS_PX)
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
            let event = report.emission.unwrap();
            assert_eq!(event.unit, report.sold);
            eprintln!(
                "slot={slot} dispatch={:?} actions={:?}",
                event.key.dispatched, event.key.action_runs
            );
            assert_eq!(event.key.dispatched.len(), 3);
            assert_eq!(event.key.action_runs.len(), 1);
            assert!(event.key.action_runs[0].1.is_ok());
            let after = chain.world_state();
            let hero = after
                .script_units
                .units
                .iter()
                .find(|u| u.handle == report.sold)
                .expect("sold unit in world");
            assert_eq!((hero.owner, hero.obj_id), (slot, record.to_be_bytes()));
            assert_eq!(
                chain.script_exec_mut().unwrap().core.player_state(slot, 1),
                Some((amount - gold) * 10)
            );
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
            super::super::command_card::bind(hud, chain, &after);
            assert_eq!(
                hud.selection_view().and_then(|v| v.entity),
                after.selection.first().copied()
            );
            if amount == gold {
                let retry = submit(chain, &plan, cell, record as u32, seller).unwrap();
                assert_eq!(retry.gate_code, 8);
                assert!(retry.emission.is_none() && retry.charged.is_none());
                assert_eq!(
                    chain.world_state().script_units.units.len(),
                    after.script_units.units.len()
                );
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
            assert_eq!(report2.charged.unwrap().gold, gold2);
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
            assert_eq!(
                chain.script_exec_mut().unwrap().core.player_state(slot, 1),
                Some(0)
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
