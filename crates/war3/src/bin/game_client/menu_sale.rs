#[test]
fn dota_menu_sale_from_cursor() {
    use war3::game_hud::resources::player_state_read;
    use war3::jass::slot_kind;
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};
    use war3::script_runtime::tick_exec::PurchaseOutcome;
    use war3::world_entry::{project_world_to_screen, unit_cost_from_table, PICK_RADIUS_PX};
    for local_slot in [1, 7] {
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
        let tavern = include_str!("../../../../../evidence/summaries/e0323-opening-camera-a.txt")
            .lines()
            .find(|line| line.starts_with("NEUTRAL ") && line.contains("sellunits=Sellunits="))
            .unwrap()
            .split_whitespace()
            .nth(1)
            .unwrap();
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
        super::super::command_card::bind(hud, chain, &selected);
        let [a, b, c, d] = hud.command_button_bounds()[0].unwrap();
        let cell = hud.command_button_at([(a + c) / 2., (b + d) / 2.]).unwrap();
        let view = hud.selection_view().unwrap();
        let seller = view.entity.unwrap();
        assert_eq!(seller, shop.entity);
        let record = view.command_bindings[cell].unwrap() as i32;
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
            let report = chain.purchase_for_entity_gated(seller, record).unwrap();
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
                let retry = chain.purchase_for_entity_gated(seller, record).unwrap();
                assert_eq!(retry.gate_code, 8);
                assert!(retry.emission.is_none() && retry.charged.is_none());
                assert_eq!(
                    chain.world_state().script_units.units.len(),
                    after.script_units.units.len()
                );
            }
            break;
        }
    }
}
