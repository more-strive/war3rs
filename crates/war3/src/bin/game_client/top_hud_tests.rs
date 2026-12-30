//! E-0209, E-0333, E-0337, E-0313. Exercise the same Play handoff, clock
//! projection and draw list as the window.
use super::{world_build::launch_world, Args, session_hud};
use std::path::Path;
use war3::frame_driver::FrameInput;
use war3::game_hud::{HudRuntime, UpperButtonInput};
use war3::game_session::{PlayRequest, PLAY_REQUEST_GATE_BIT};
use war3::glue::getstr::GetStringTables;
use war3::jass::slot_kind;
use war3::math::softfloat::{int_to_f32, soft_add, soft_div, soft_mul};
use war3::menuflow::PlayHandoff;
use war3::world_entry::WorldEntryChain;
use war3::world_state::ClockSnapshot;
use war3::world_runtime::fx_env::daynight::DayNightState;

fn sync_clock(hud: &mut HudRuntime, chain: &mut WorldEntryChain) {
    let clock = chain.world_state().clock;
    let lane = chain.script_exec_mut().expect("script lane");
    hud.sync_clock(&clock, &lane.core.fx_env().daynight);
}

#[test]
fn top_hud_dota_play() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    let root = data.join("WarcraftIIIFrozenThrone");
    let map = data.join("DotA v6.83d.w3x");
    if !root.join("Game.dll").is_file() || !map.is_file() {
        assert_ne!(std::env::var("WAR3_REQUIRE_DOTA_CORPUS").as_deref(), Ok("1"));
        eprintln!("SKIP_ENV missing DotA or baseline install");
        return;
    }
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};
    let int = |value| Slot { kind: slot_kind::INTEGER, value };
    let real = |value: f32| Slot { kind: slot_kind::REAL, value: value.to_bits() as i32 };
    let boolean = |value: bool| Slot { kind: slot_kind::BOOLEAN, value: i32::from(value) };
    for local_slot in [1, 7] {
        let args = Args { local_slot, open_gate: true, ..Args::default() };
        let handoff = PlayHandoff {
            request: PlayRequest {
                map_path: map.clone(),
                flags: PLAY_REQUEST_GATE_BIT,
                game_type_flags: 0,
            },
            adv_flags: 0,
            multiplayer: false,
        };
        let mut launch = launch_world(&args, &root, map.to_str().unwrap(), Some(handoff), true).unwrap();
        let hud = &mut launch.hud;
        let (a, b) = hud.upper_string_domains().unwrap();
        let strings = GetStringTables::from_domains(&a, &b);
        let mut arc = war3::mapload::MapArchive::open(&map).unwrap();
        let skin = war3::profile::parse(&arc.read(b"war3mapSkin.txt").unwrap());
        for key in ["KEY_QUESTS", "QUESTS", "UPKEEP_NONE", "RESOURCE_UBERTIP_GOLD"] {
            assert_eq!(strings.get(key, 256).as_deref(), skin.section("FrameDef").unwrap().value(key, 0));
        }
        assert!(strings.get("KEY_MENU", 256).is_some());
        let (indicator_texture, indicator_bounds) = hud
            .indicator_frame()
            .map(|f| (f.texture.clone(), f.bounds()))
            .expect("TimeOfDayIndicator skin frame");
        assert!(!indicator_texture.is_empty());
        for frame in 0..=250 {
            launch.driver.push_frame(FrameInput::tick(frame * 32));
        }
        {
            let chain = launch.driver.chain_mut();
            eprintln!("GAME_MS {}", chain.world_state().clock.game_ms);
            let domain = session_hud::domain_snapshot(&chain.world_state(), &[local_slot]);
            let core = &chain.script_exec_mut().unwrap().core;
            eprintln!("LOCAL {:?}", core.map_host().local_slot);
            eprintln!(
                "TOP slot={local_slot} values={:?} quests={:?} board={:?} day={:?} rate={:?}",
                session_hud::CONSUMED_STATES.map(|s| domain.station_value(local_slot, s)),
                core.quest_board().quests.order(),
                core.quest_board().hud.active_multiboard,
                core.fx_env().daynight.time_of_day,
                core.fx_env().daynight.driver_token
            );
            let read = |chain: &mut WorldEntryChain| {
                session_hud::domain_snapshot(&chain.world_state(), &[local_slot]).station_frames(
                    local_slot, launch.hud_row_selector, &launch.hud_misc, Some(&strings),
                )
            };
            let initial = read(chain);
            assert_eq!(initial.texts[2], strings.get("UPKEEP_NONE", 256));
            assert!(initial.texts.iter().all(Option::is_some), "{initial:?}");
            let world = chain.world_state();
            let (seller, unit) = world
                .script_units
                .units
                .iter()
                .find_map(|u| {
                    let ability = chain.sell_ability_for_entity(u.entity)?;
                    let unit = *ability.sell_table.first()?;
                    Some((u.entity, unit))
                })
                .expect("live seller");
            let (costs, _, _) = super::cmd_prices::load_balance_table(&root, map.to_str().unwrap());
            let id = String::from_utf8(unit.to_be_bytes().to_vec()).unwrap();
            let (gold, lumber) = super::cmd_prices::gold_lumber(&costs, &id);
            assert!(gold > 0);
            let core = &mut chain.script_exec_mut().unwrap().core;
            let p = core.try_call("Player", &[int(local_slot)]).unwrap();
            assert_eq!(core.try_call("GetLocalPlayer", &[]).unwrap(), p);
            let other_slot = if local_slot == 1 { 7 } else { 1 };
            let other_gold = core.player_state(other_slot, 1);
            for (state, value) in [(1, 2 * gold), (2, gold + lumber), (4, 7), (5, 3), (6, 8)] {
                core.try_call("SetPlayerState", &[p, int(state), int(value)]).unwrap();
                assert_eq!(core.try_call("GetPlayerState", &[p, int(state)]).unwrap().value, value);
            }
            let before_order = chain.world_state();
            let prior_projection = session_hud::domain_snapshot(&before_order, &[local_slot, other_slot]);
            assert_eq!(prior_projection.state_value(local_slot, 1), Some(20 * gold));
            assert_eq!(prior_projection.state_value(other_slot, 1), other_gold);
            let modified = read(chain);
            assert_eq!(modified.texts[0], Some((gold * 2).to_string()));
            assert_eq!(modified.texts[1], Some((gold + lumber).to_string()));
            assert_eq!(modified.texts[3].as_deref(), Some("3/7"));
            let report = chain.purchase_for_entity_gated(seller, unit).unwrap();
            assert!(report.charged.is_some(), "{report:?}");
            let after = read(chain);
            assert_eq!(after.texts[0], Some(gold.to_string()));
            assert_eq!(after.texts[1], Some(gold.to_string()));
            let core = &mut chain.script_exec_mut().unwrap().core;
            assert_eq!(core.try_call("GetPlayerState", &[p, int(1)]).unwrap().value, gold);
            assert_eq!(core.player_state(other_slot, 1), other_gold);
            let frozen = session_hud::domain_snapshot(&before_order, &[local_slot, other_slot]);
            assert_eq!(frozen, prior_projection);
            let latest = session_hud::domain_snapshot(&chain.world_state(), &[local_slot]);
            assert_eq!(latest.state_value(local_slot, 1), Some(10 * gold));
            eprintln!("HUD-BUY slot={local_slot} unit={id} before={modified:?} after={after:?}");
        }

        // E-0313 E1: the reading follows world time, rate and pause state.
        let (r0, day0, rate0, mut expected, mut prev_ms, mut prev_bits, mut prev_paused) = {
            let chain = launch.driver.chain_mut();
            sync_clock(hud, chain);
            let r0 = hud.clock_reading().expect("clock reading");
            let day0 = chain.script_exec_mut().unwrap().core.fx_env().daynight.clone();
            assert_eq!(r0.hours.to_bits(), day0.time_of_day.to_bits());
            assert!(!r0.paused);
            let mut classified = day0.clone();
            classified.time_of_day = r0.hours;
            classified.classify_day_night();
            assert_eq!(r0.is_day, classified.is_day != 0);
            let rate0 = day0.driver_token.expect("time driver").rate;
            assert!(rate0 > 0.0);
            let prev_ms = chain.world_state().clock.game_ms;
            let prev_bits = day0.time_of_day.to_bits();
            (r0, day0, rate0, r0.hours, prev_ms, prev_bits, r0.paused)
        };
        let _ = &day0;
        let mut advanced = false;
        for frame in 251..281 {
            launch.driver.push_frame(FrameInput::tick(frame * 32));
            let chain = launch.driver.chain_mut();
            let clock = chain.world_state().clock;
            let day = chain.script_exec_mut().unwrap().core.fx_env().daynight.clone();
            let rate = day.driver_token.map(|t| t.rate);
            let paused = clock.session_paused
                || clock.paused_flag_22bc != 0
                || day.suspend_flags != 0
                || rate.is_none();
            if day.time_of_day.to_bits() != prev_bits {
                expected = day.time_of_day;
            } else if !paused && !prev_paused && clock.game_ms != prev_ms {
                if let Some(rate) = rate {
                    let elapsed = soft_div(int_to_f32(clock.game_ms.saturating_sub(prev_ms)), 1000.);
                    expected = soft_add(expected, soft_mul(rate, elapsed));
                    if expected >= day.constants.day_hours {
                        expected = 0.0;
                    }
                }
            }
            hud.sync_clock(&clock, &day);
            let reading = hud.clock_reading().unwrap();
            assert_eq!(reading.hours.to_bits(), expected.to_bits(), "frame {frame}");
            assert_eq!(reading.paused, paused);
            advanced |= reading.hours > r0.hours;
            prev_ms = clock.game_ms;
            prev_bits = day.time_of_day.to_bits();
            prev_paused = paused;
        }
        assert!(advanced, "clock reading did not advance");

        // SuspendTimeOfDay pauses the reading and keeps its last value.
        let before_pause = hud.clock_reading().unwrap();
        {
            let chain = launch.driver.chain_mut();
            chain
                .script_exec_mut()
                .unwrap()
                .core
                .try_call("SuspendTimeOfDay", &[boolean(true)])
                .unwrap();
            let day = &chain.script_exec_mut().unwrap().core.fx_env().daynight;
            assert_ne!(day.suspend_flags & 1, 0);
            assert!(day.driver_token.is_none());
        }
        for frame in 281..291 {
            launch.driver.push_frame(FrameInput::tick(frame * 32));
            let chain = launch.driver.chain_mut();
            let clock = chain.world_state().clock;
            let day = chain.script_exec_mut().unwrap().core.fx_env().daynight.clone();
            hud.sync_clock(&clock, &day);
            let reading = hud.clock_reading().unwrap();
            assert!(reading.paused);
            if day.time_of_day.to_bits() == prev_bits {
                assert_eq!(reading.hours.to_bits(), before_pause.hours.to_bits());
            } else {
                assert_eq!(reading.hours.to_bits(), day.time_of_day.to_bits());
            }
            prev_bits = day.time_of_day.to_bits();
        }
        {
            let chain = launch.driver.chain_mut();
            chain
                .script_exec_mut()
                .unwrap()
                .core
                .try_call("SuspendTimeOfDay", &[boolean(false)])
                .unwrap();
            let day = &chain.script_exec_mut().unwrap().core.fx_env().daynight;
            assert_eq!(day.suspend_flags & 1, 0);
            assert!(day.driver_token.is_some());
            sync_clock(hud, chain);
        }
        let resumed = hud.clock_reading().unwrap();
        assert!(!resumed.paused);

        // SetFloatGameState(2) replaces time and day/night classification.
        for value in [2.0f32, 12.0, 20.0] {
            let chain = launch.driver.chain_mut();
            chain
                .script_exec_mut()
                .unwrap()
                .core
                .try_call("SetFloatGameState", &[int(2), real(value)])
                .unwrap();
            sync_clock(hud, chain);
            let reading = hud.clock_reading().unwrap();
            let day = chain.script_exec_mut().unwrap().core.fx_env().daynight.clone();
            assert_eq!(reading.hours.to_bits(), value.to_bits());
            assert_eq!(reading.hours.to_bits(), day.time_of_day.to_bits());
            assert_eq!(
                reading.is_day,
                value >= day.constants.dawn && value < day.constants.dusk,
                "{value}"
            );
        }
        // SetTimeOfDayScale rearms the driver with the new rate.
        {
            let chain = launch.driver.chain_mut();
            chain
                .script_exec_mut()
                .unwrap()
                .core
                .try_call("SetTimeOfDayScale", &[real(2.0)])
                .unwrap();
            let day = &chain.script_exec_mut().unwrap().core.fx_env().daynight;
            let expected_rate = DayNightState::compute_rate(
                day.get_time_of_day_scale(), day.constants.day_hours, day.constants.day_length,
            );
            let rate = day.driver_token.expect("rearmed driver").rate;
            assert_eq!(rate.to_bits(), expected_rate.to_bits());
            assert_ne!(rate.to_bits(), rate0.to_bits());
            sync_clock(hud, chain);
        }
        assert!(!hud.clock_reading().unwrap().paused);

        // E-0313 E1 edge cases: wrap zeroes the projected time, a rewound
        // game clock supersedes extrapolation, pause flags hold the last value,
        // and a changed source TIME_OF_DAY still wins while paused.
        {
            let chain = launch.driver.chain_mut();
            let mut day = chain.script_exec_mut().unwrap().core.fx_env().daynight.clone();
            let clock = chain.world_state().clock;
            let day_hours = day.constants.day_hours;
            assert!(day.driver_token.is_some());
            let clock_at = |ms: i32| ClockSnapshot { game_ms: ms, ..clock };
            day.time_of_day = day_hours - 0.001;
            hud.sync_clock(&clock_at(10_000_000), &day);
            assert_eq!(
                hud.clock_reading().unwrap().hours.to_bits(),
                day.time_of_day.to_bits()
            );
            hud.sync_clock(&clock_at(10_005_000), &day);
            let wrapped = hud.clock_reading().unwrap();
            assert_eq!(wrapped.hours.to_bits(), 0.0f32.to_bits());
            let mut classified = day.clone();
            classified.time_of_day = 0.0;
            classified.classify_day_night();
            assert_eq!(wrapped.is_day, classified.is_day != 0);
            assert!(!wrapped.paused);

            day.time_of_day = 5.0;
            hud.sync_clock(&clock_at(2_000), &day);
            assert_eq!(hud.clock_reading().unwrap().hours.to_bits(), 5.0f32.to_bits());
            hud.sync_clock(&clock_at(500), &day);
            assert_eq!(hud.clock_reading().unwrap().hours.to_bits(), 5.0f32.to_bits());

            let paused_clock = ClockSnapshot { session_paused: true, ..clock_at(900) };
            hud.sync_clock(&paused_clock, &day);
            let paused_reading = hud.clock_reading().unwrap();
            assert!(paused_reading.paused);
            assert_eq!(paused_reading.hours.to_bits(), 5.0f32.to_bits());
            day.time_of_day = 9.0;
            hud.sync_clock(&ClockSnapshot { paused_flag_22bc: 1, ..clock_at(1_000) }, &day);
            let changed = hud.clock_reading().unwrap();
            assert!(changed.paused);
            assert_eq!(changed.hours.to_bits(), 9.0f32.to_bits());
            day.driver_token = None;
            hud.sync_clock(&clock_at(1_500), &day);
            let absent = hud.clock_reading().unwrap();
            assert!(absent.paused);
            assert_eq!(absent.hours.to_bits(), 9.0f32.to_bits());
        }

        {
            let chain = launch.driver.chain_mut();
            let boards = chain.script_exec_mut().unwrap().core.quest_board();
            assert!(!boards.hud.quest_button_enabled);
            hud.sync_quests(boards);
        }
        super::match_menu::verify_upper_disabled_quests(hud);
        {
            let chain = launch.driver.chain_mut();
            let boards = chain.script_exec_mut().unwrap().core.quest_board_mut();
            boards.create_quest();
            hud.sync_quests(boards);
        }
        assert!(hud.upper_enabled(0));
        super::match_menu::verify_upper_controls(hud);
        super::windowed::verify_modal_cursor_routing(hud);

        let mut normalized: Option<Vec<[f32; 4]>> = None;
        for (w, h) in [(800, 600), (1280, 720), (1920, 1080), (2560, 1440)] {
            hud.resize_viewport(w, h);
            let bounds = hud.upper_button_bounds();
            assert!(bounds.iter().all(Option::is_some), "{w}x{h} {bounds:?}");
            let norm: Vec<[f32; 4]> = bounds
                .iter()
                .map(|b| {
                    let [x0, y0, x1, y1] = b.unwrap();
                    assert!(x0 >= 0.0 && y0 >= 0.0 && x1 <= w as f32 && y1 <= h as f32, "{w}x{h} {b:?}");
                    assert!(x1 > x0 && y1 > y0, "{w}x{h} {b:?}");
                    [x0 / w as f32, y0 / h as f32, x1 / w as f32, y1 / h as f32]
                })
                .collect();
            if let Some(prev) = &normalized {
                for (a, b) in prev.iter().zip(&norm) {
                    for k in 0..4 {
                        assert!((a[k] - b[k]).abs() < 1e-4, "{w}x{h} {:?} vs {:?}", prev, norm);
                    }
                }
            } else {
                normalized = Some(norm);
            }
            let (bare, _) = hud.first_frame_with_controls(None, None);
            let (list, stats) = hud.first_frame_with_controls(None, Some(UpperButtonInput::default()));
            assert!(stats.ui_built);
            assert_eq!(
                list.quads.len(),
                bare.quads.len() + 5,
                "{w}x{h}: clock indicator plus four top buttons"
            );
            let [l, t, r, b] = indicator_bounds;
            let sx = w as f32 / 0.8;
            let sy = h as f32 / 0.6;
            let expected_dst = [l * sx, h as f32 - t * sy, r * sx, h as f32 - b * sy];
            let clock_quad = list.quads.iter().find(|q| {
                q.dst.iter().zip(expected_dst.iter()).all(|(a, b)| (a - b).abs() < 0.01)
            });
            let Some(clock_quad) = clock_quad else {
                panic!("clock quad at {w}x{h}: expected {expected_dst:?} bounds {indicator_bounds:?}");
            };
            assert_eq!(list.textures[clock_quad.texture as usize], indicator_texture);
            assert!(expected_dst.iter().enumerate().all(|(i, v)| {
                *v >= -0.01 && *v <= [w as f32, h as f32][i % 2] + 0.01
            }), "{w}x{h} {expected_dst:?}");
            for icon in ["LumberIcon", "SupplyIcon"] {
                let path = skin.section("CustomSkin").unwrap().value(icon, 0).unwrap();
                assert!(list.quads.iter().any(|q| list.textures[q.texture as usize].starts_with(path)), "{icon} {:?}", list.textures);
                assert!(!stats.missing_textures.iter().any(|s| s.starts_with(path)));
            }
        }
    }
}
