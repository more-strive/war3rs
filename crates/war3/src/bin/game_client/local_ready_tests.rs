// Uses the product world assembly and FrameDriver. The menu click-to-handoff
// regression lives in menuflow; the handoff here is its input at the next seam.
#[test]
fn dota_local_ready_and_clock_inputs() {
    use war3::frame_driver::FrameInput;
    use war3::game_session::LoadOrigin;
    use war3::netcmd::chain::ChainRecord;
    use war3::netsession::state;
    use war3::script_runtime::stream_vm::NativeBridge;
    use war3::script_runtime::tick_exec::{FireTarget, TriggerJournalOp};
    use war3::tick_runtime::JournalOp;
    use war3::world_entry::ChainPhase;

    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    let root = corpus.join("WarcraftIIIFrozenThrone");
    let map = corpus.join("DotA v6.83d.w3x");
    if install_root_missing(&root).is_some() || !map.is_file() {
        assert_ne!(
            std::env::var("WAR3_REQUIRE_DOTA_CORPUS").as_deref(),
            Ok("1")
        );
        eprintln!("SKIP_ENV missing DotA or baseline install");
        return;
    }
    assert_eq!(
        sha256_file(&map).unwrap(),
        "f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c"
    );

    for menu in [true, false] {
        for local_slot in [1, 7] {
            let handoff = menu.then(|| PlayHandoff {
                request: PlayRequest {
                    map_path: map.clone(),
                    flags: PLAY_REQUEST_GATE_BIT,
                    game_type_flags: 0,
                },
                adv_flags: 0,
                multiplayer: false,
            });
            let args = Args {
                local_slot,
                ..Args::default()
            };
            let launch = launch_world(&args, &root, map.to_str().unwrap(), handoff, false)
                .expect("config and main complete through product world assembly");
            let mut driver = launch.driver;
            let origin = driver.chain().session().origin();
            assert_eq!(
                matches!(origin, LoadOrigin::MenuPlay { gate_bit: true }),
                menu
            );
            assert_eq!(
                driver.chain().session().script_runtime().source().is_none(),
                menu
            );

            let frame = driver.push_frame(FrameInput::tick(0));
            assert_eq!(frame.chain_phase_after, ChainPhase::WorldInitialized);
            for ts in (25..=6000).step_by(25) {
                let frame = driver.push_frame(FrameInput::tick(ts));
                assert_eq!(frame.chain_phase_after, ChainPhase::WorldInitialized);
                assert_eq!(frame.game_ms, 0);
                assert_eq!(frame.drive.unwrap().cause.game_ticks, 0);
            }
            assert!(driver.chain().chain_routes().is_empty());
            assert!(driver.chain().last_script_ticks().is_empty());
            let core = &mut driver.chain_mut().script_exec_mut().unwrap().core;
            let local = core.try_call("GetLocalPlayer", &[]).unwrap();
            assert_eq!(
                local.value,
                war3::script_runtime::tick_exec::PLAYER_HANDLE_BASE + local_slot
            );
            let slot_state = core.try_call("GetPlayerSlotState", &[local]).unwrap();
            let boot_gold = core.player_state(local_slot, 1);
            eprintln!(
                "DOTA-DEFAULT origin={origin:?} slot={local_slot} frame_ms=0..6000 game_ms=0 timer_sec=unsupplied ready=0 ticks=0 callbacks=0 slot_state={} raw_gold={boot_gold:?}",
                slot_state.value,
            );
            assert_eq!(
                slot_state.value, 0,
                "local handle alone provides no joined state"
            );

            // Supply only the two prerequisite stations and one ready record.
            // World assembly has already run main. The separate chain_live
            // regression covers the GameStart record and its start request.
            // Start a fresh diagnostic input timeline. The closed clock has
            // not consumed any default-frame timestamps.
            driver.act(|chain, host| {
                chain
                    .net_join(host, 0, 1, true, &[0; DESCRIPTOR_DWORDS], 1, 7)
                    .unwrap();
                chain.net_event_state3(host, 0, 1).unwrap();
                chain.push_command_record(ChainRecord::new(
                    0x1c,
                    1u32.to_le_bytes().to_vec(),
                    0,
                    false,
                ));
            });
            let ready = driver.push_frame(FrameInput::tick(0));
            assert_eq!(ready.game_state, state::PLAYING);
            assert_eq!(ready.game_ms, 0);
            assert_eq!(driver.chain().chain_routes().len(), 1);
            assert_eq!(driver.chain().chain_routes()[0].frame, 0x1c);

            // Diagnostic inputs only: the product path leaves per-caller
            // tick-handler registration polarity unproven (E-0231). Register
            // explicitly so the GameTick downstream gate reads are observable.
            driver.chain_mut().register_tick_handlers();
            let journal_start = driver.chain().ticks().journal().len();
            let clock_only = driver.push_frame(FrameInput::tick(25));
            assert!(
                clock_only.game_ms > 0,
                "credit alone advances the game clock"
            );
            let game_ticks = clock_only.drive.unwrap().cause.game_ticks;
            let chain = driver.chain();
            assert!(chain.last_script_ticks().is_empty());
            let closed_timer_taps = chain.ticks().journal()[journal_start..]
                .iter()
                .filter(|entry| matches!(entry.op, JournalOp::TimerDomainTap { gate_open: false }))
                .count();
            assert_eq!(closed_timer_taps, game_ticks as usize);
            eprintln!(
                "DOTA-DIAGNOSTIC-CLOCK-ONLY origin={origin:?} slot={local_slot} frame_ms=25 game_ms={} ticks={} timer_sec=unsupplied handlers=explicit",
                clock_only.game_ms,
                game_ticks,
            );

            driver.host_mut().timer_clock = true;
            let mut timer_start = 0;
            let mut timer_event = 0;
            let mut actions = 0;
            let mut first_gold = None;
            let mut first_other_write = None;
            let mut previous_game_ms = clock_only.game_ms;
            let mut journal_from = driver
                .chain_mut()
                .script_exec_mut()
                .unwrap()
                .core
                .trigger_journal()
                .len();
            for ts in (50..=6000).step_by(25) {
                let timer_sec = ts as f32 / 1000.0;
                driver.host_mut().now_sec = timer_sec;
                let frame = driver.push_frame(FrameInput::tick(ts));
                assert!(frame.game_ms > previous_game_ms);
                previous_game_ms = frame.game_ms;
                let chain = driver.chain_mut();
                for fire in chain
                    .last_script_ticks()
                    .iter()
                    .flat_map(|tick| &tick.fires)
                {
                    match fire.target {
                        Some(FireTarget::Timer { .. }) => timer_start += 1,
                        Some(FireTarget::Trigger { .. }) => timer_event += 1,
                        _ => {}
                    }
                    actions += fire.action_runs.len();
                }
                let core = &chain.script_exec_mut().unwrap().core;
                let journal = core.trigger_journal();
                if first_gold.is_none() || first_other_write.is_none() {
                    for entry in &journal[journal_from..] {
                        match entry.op {
                            TriggerJournalOp::PlayerStateWritten {
                                slot,
                                state: 1,
                                argument,
                                raw,
                            } => {
                                if first_gold.is_none() {
                                    first_gold =
                                        Some((ts, frame.game_ms, slot, argument, raw));
                                }
                            }
                            TriggerJournalOp::PlayerStateWritten {
                                slot,
                                state,
                                argument,
                                raw,
                            } => {
                                if first_other_write.is_none() {
                                    first_other_write =
                                        Some((ts, frame.game_ms, slot, state, argument, raw));
                                }
                            }
                            _ => {}
                        }
                    }
                }
                journal_from = journal.len();
                if [1000, 3000, 6000].contains(&ts) {
                    let gold = core.player_state(local_slot, 1);
                    let snapshot = chain.world_state();
                    let hud = super::super::session_hud::domain_snapshot(&snapshot, &[local_slot]);
                    eprintln!(
                        "DOTA-DIAGNOSTIC origin={origin:?} slot={local_slot} frame_ms={ts} game_ms={} timer_sec={timer_sec} timer_start={timer_start} timer_event={timer_event} actions={actions} first_gold={first_gold:?} first_other_write={first_other_write:?} raw_gold={gold:?} hud_gold={:?}",
                        frame.game_ms,
                        hud.station_value(local_slot, 1),
                    );
                }
            }
            assert!(timer_start > 0 && timer_event > 0 && actions > 0);
            assert_eq!(driver.chain().chain_routes().len(), 1);
        }
    }
}
