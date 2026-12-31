// Uses the product world assembly and FrameDriver. The menu click-to-handoff
// regression lives in menuflow; the handoff here is its input at the next seam.
#[test]
fn dota_local_ready_and_clock_inputs() {
    use war3::frame_driver::FrameInput;
    use war3::game_session::LoadOrigin;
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
    assert_dota_identity(&map);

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
            let launch = launch_without_local_session(&args, &root, map.to_str().unwrap(), handoff, false)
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
            // 0x1c 来源契约（E-0342 增补 D/R665）：原版唯一上游＝NetClient 全员
            // 装载链（`6f859e60` 全员 `[rec+0x80]&1`→`6f850780(1)`→EvtSched 槽
            // 0x18→`6f30b8c0`→`6f30b940(0x1c)`），非 `env+0x614` 流路；此处 0x1c
            // 记录是产品装配栈的诊断 harness 输入，不代表生产者接线已完成。
            // Start a fresh diagnostic input timeline. The closed clock has
            // not consumed any default-frame timestamps.
            driver.act(|chain, host| {
                chain
                    .net_join(host, 0, 1, true, &[0; DESCRIPTOR_DWORDS], 1, 7)
                    .unwrap();
                chain.net_event_state3(host, 0, 1).unwrap();
                chain.push_command_record(war3::world_entry::local_ready::game_ready_record());
            });
            let ready = driver.push_frame(FrameInput::tick(0));
            assert_eq!(ready.game_state, state::PLAYING);
            assert_eq!(ready.game_ms, 0);
            assert_eq!(driver.chain().chain_routes().len(), 1);
            assert_eq!(driver.chain().chain_routes()[0].frame, 0x1c);
            assert!(!driver
                .chain()
                .ticks()
                .journal()
                .iter()
                .any(|entry| matches!(entry.op, JournalOp::HandlersRegistered { .. })));

            // The injected record has no local GameReady subscriber. Register
            // explicitly to observe diagnostic GameTick downstream reads.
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
                                    first_gold = Some((ts, frame.game_ms, slot, argument, raw));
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

/// 0x1c→PLAYING 契约来源注记＋误配用例（E-0342 增补 D/R665 写码契约表）。
///
/// 原版唯一生产上游＝NetClient 全员装载链：`FUN_6f859e60`（全员
/// `[rec+0x80]&1` 就绪，callers `6f860d70/6f8620e0`）→`FUN_6f850780(1)`
/// →`FUN_6f84c9a0`→`FUN_6f850ab0`(EvtSched 槽 0x18)→`FUN_6f0578d0`
/// →`FUN_6f05b2b0`→`FUN_6f05b1e0`/`FUN_6f05ae90`→`FUN_6f30b8c0`
/// →`FUN_6f30b940(type=0x1c)`→`FUN_6f310900→6f312740(4)`；**不是**
/// `env+0x614` 子状态流路（本地恒 0）。本测试只证产品装配栈对 0x1c
/// 输入的误配边界：截断载荷、kind!=1、源态未到 STATE_3 均不得开走时门。
#[test]
fn dota_local_ready_record_source_contract_and_mismatches() {
    use war3::frame_driver::FrameInput;
    use war3::netcmd::chain::ChainRecord;
    use war3::netsession::state;
    use war3::world_entry::{ChainPhase, ChainRouteOutcome};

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
    assert_dota_identity(&map);

    let args = Args {
        local_slot: 1,
        ..Args::default()
    };
    let launch = launch_without_local_session(&args, &root, map.to_str().unwrap(), None, false)
        .expect("config and main complete through product world assembly");
    let mut driver = launch.driver;
    let boot = driver.push_frame(FrameInput::tick(0));
    assert_eq!(boot.chain_phase_after, ChainPhase::WorldInitialized);
    assert_eq!(boot.game_ms, 0);
    let boot_state = boot.game_state;
    assert_ne!(boot_state, state::PLAYING, "装配完成不开走时门");

    // 误配①：源态未到 STATE_3（boot_state，本地 NONE）就投 0x1c(kind=1)
    // → 站回调恒返 true，但 SetGameState 转移表拒绝；状不变、门不开。
    driver.act(|chain, _| {
        chain.push_command_record(ChainRecord::new(
            0x1c,
            1u32.to_le_bytes().to_vec(),
            0,
            false,
        ));
    });
    let bad_origin = driver.push_frame(FrameInput::tick(25));
    assert_eq!(bad_origin.game_state, boot_state, "非法源态被拒");
    assert_eq!(bad_origin.game_ms, 0);
    let route = *driver.chain().chain_routes().last().unwrap();
    assert_eq!(route.frame, 0x1c);
    assert_eq!(route.outcome, ChainRouteOutcome::Playing { accepted: true });
    assert_eq!(route.state_before, boot_state);
    assert_eq!(route.state_after, boot_state);

    // 合法前置：join(1) + state3(3)；无 0x1c 时门仍闭（game_ms=0）。
    driver.act(|chain, host| {
        chain
            .net_join(host, 0, 1, true, &[0; DESCRIPTOR_DWORDS], 1, 7)
            .unwrap();
        chain.net_event_state3(host, 0, 1).unwrap();
    });
    let pre = driver.push_frame(FrameInput::tick(50));
    assert_eq!(pre.game_state, state::STATE_3);
    assert_eq!(pre.game_ms, 0);

    // 误配②：0x1c 截断载荷（3B<4B）→ ParseError，不回调、门闭。
    driver.act(|chain, _| {
        chain.push_command_record(ChainRecord::new(0x1c, vec![1, 0, 0], 0, false));
    });
    let short = driver.push_frame(FrameInput::tick(75));
    assert_eq!(short.game_state, state::STATE_3);
    assert_eq!(short.game_ms, 0);
    let route = *driver.chain().chain_routes().last().unwrap();
    assert_eq!(route.frame, 0x1c);
    assert_eq!(route.outcome, ChainRouteOutcome::ParseError { len: 3 });

    // 误配③：0x1c kind!=1（载荷=2）→ accepted 但状态不变、门闭。
    driver.act(|chain, _| {
        chain.push_command_record(ChainRecord::new(
            0x1c,
            2u32.to_le_bytes().to_vec(),
            0,
            false,
        ));
    });
    let wrong_kind = driver.push_frame(FrameInput::tick(100));
    assert_eq!(wrong_kind.game_state, state::STATE_3);
    assert_eq!(wrong_kind.game_ms, 0);
    let route = *driver.chain().chain_routes().last().unwrap();
    assert_eq!(route.kind, Some(2));
    assert_eq!(route.state_before, state::STATE_3);
    assert_eq!(route.state_after, state::STATE_3);

    // 正配：0x1c(kind=1) 且源态 STATE_3 → PLAYING；开门帧不补算旧时间。
    driver.act(|chain, _| {
        chain.push_command_record(war3::world_entry::local_ready::game_ready_record());
    });
    let ready = driver.push_frame(FrameInput::tick(125));
    assert_eq!(ready.game_state, state::PLAYING);
    assert_eq!(ready.game_ms, 0);
    let route = *driver.chain().chain_routes().last().unwrap();
    assert_eq!(route.outcome, ChainRouteOutcome::Playing { accepted: true });
    assert_eq!(route.state_before, state::STATE_3);
    assert_eq!(route.state_after, state::PLAYING);

    // 开门后下一帧走时门才推进游戏毫秒。
    let running = driver.push_frame(FrameInput::tick(150));
    assert_eq!(running.game_state, state::PLAYING);
    assert!(running.game_ms > 0, "PLAYING 后走时门开");
}

/// E-0342 消费窗：本地 GameReady 完成边沿消费面（`world_entry::local_ready`）
/// 全边界：等待/空参与集合/部分完成/全员完成/重复完成/错误 kind/短载荷/错误
/// 会话状态。成功=恰一次原版 0x1c 记录（4B 参数 1）入队→3→4→后续受信用/
/// 调度合同约束的 GameTick；失败=状态与游戏钟保持。
#[test]
fn dota_local_ready_edge_consumption_surface_and_mismatches() {
    use war3::frame_driver::FrameInput;
    use war3::glue::w3gs::TcpW3gsPacket;
    use war3::netcmd::chain::ChainRecord;
    use war3::netsession::state;
    use war3::tick_runtime::JournalOp;
    use war3::world_entry::local_ready::{
        client_stage, game_ready_record, LocalReadyEdge, LocalReadyEdgeOutcome,
        LocalReadyParticipant, GAME_READY_FRAME, GAME_READY_PARAM,
    };
    use war3::world_entry::{ChainPhase, ChainRouteOutcome};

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
    assert_dota_identity(&map);

    let args = Args {
        local_slot: 1,
        ..Args::default()
    };
    let launch = launch_without_local_session(&args, &root, map.to_str().unwrap(), None, false)
        .expect("config and main complete through product world assembly");
    let mut driver = launch.driver;
    let boot = driver.push_frame(FrameInput::tick(0));
    assert_eq!(boot.chain_phase_after, ChainPhase::WorldInitialized);
    assert_eq!(
        boot.game_state,
        state::NONE,
        "诊断入口在注入记录前停在 NONE"
    );
    assert_eq!(boot.game_ms, 0);
    assert!(driver.chain().chain_routes().is_empty());
    assert_eq!(driver.chain().command_chain().len(), 0);

    // 错误会话状态：NONE 下全员完成边沿仍按原版产 0x1c 入队，但 netsession
    // 转移表拒绝（状态/游戏钟保持）。
    let mut wrong_state =
        LocalReadyEdge::at_load_check_station([LocalReadyParticipant::new(1, true)]);
    assert_eq!(wrong_state.stage_0130(), client_stage::LOAD_READY_CHECK);
    let outcome = driver.act(|chain, _| chain.consume_local_ready_edge(&mut wrong_state));
    assert_eq!(outcome, LocalReadyEdgeOutcome::Queued);
    assert_eq!(wrong_state.stage_0130(), client_stage::ALL_LOADED_FIRED);
    assert_eq!(driver.chain().command_chain().len(), 1, "恰一条记录入队");
    {
        let record = &driver.chain().command_chain().records()[0];
        assert_eq!(record.frame, GAME_READY_FRAME);
        assert_eq!(record.data, GAME_READY_PARAM.to_le_bytes().to_vec());
        let canonical = game_ready_record();
        assert_eq!(record.frame, canonical.frame);
        assert_eq!(record.data, canonical.data);
    }
    let rejected = driver.push_frame(FrameInput::tick(25));
    assert_eq!(rejected.game_state, state::NONE, "非法源态被拒");
    assert_eq!(rejected.game_ms, 0);
    assert_eq!(driver.chain().command_chain().len(), 0, "记录已被走查消费");
    assert_eq!(driver.chain().chain_routes().len(), 1);
    let route = driver.chain().chain_routes()[0];
    assert_eq!(route.frame, 0x1c);
    assert_eq!(route.kind, Some(1));
    assert_eq!(route.outcome, ChainRouteOutcome::Playing { accepted: true });
    assert_eq!(route.state_before, state::NONE);
    assert_eq!(route.state_after, state::NONE);
    let duplicate = driver.act(|chain, _| chain.consume_local_ready_edge(&mut wrong_state));
    assert_eq!(duplicate, LocalReadyEdgeOutcome::AlreadyFired);
    assert_eq!(driver.chain().command_chain().len(), 0);

    // 合法前置：join + state3（显式站点输入；正式路径的 0x1b 记录源仍缺）。
    driver.act(|chain, host| {
        chain
            .net_join(host, 0, 1, true, &[0; DESCRIPTOR_DWORDS], 1, 7)
            .unwrap();
        chain.net_event_state3(host, 0, 1).unwrap();
    });
    let pre = driver.push_frame(FrameInput::tick(50));
    assert_eq!(pre.game_state, state::STATE_3);
    assert_eq!(pre.game_ms, 0);
    assert_eq!(driver.chain().chain_routes().len(), 1);

    // 等待：边沿到达但参与者均未装载完成 → 不入队。
    let mut waiting = LocalReadyEdge::at_load_check_station([
        LocalReadyParticipant::new(1, false),
        LocalReadyParticipant::new(2, false),
    ]);
    let outcome = driver.act(|chain, _| chain.consume_local_ready_edge(&mut waiting));
    assert_eq!(
        outcome,
        LocalReadyEdgeOutcome::Waiting { ready: 0, total: 2 }
    );
    assert_eq!(driver.chain().command_chain().len(), 0);
    let w = driver.push_frame(FrameInput::tick(75));
    assert_eq!(w.game_state, state::STATE_3);
    assert_eq!(w.game_ms, 0);
    assert_eq!(driver.chain().chain_routes().len(), 1);

    // 空参与集合：原版 FUN_6f859e60 早退 → 不入队。
    let mut empty = LocalReadyEdge::at_load_check_station(Vec::<LocalReadyParticipant>::new());
    assert!(empty.participants().is_empty());
    let outcome = driver.act(|chain, _| chain.consume_local_ready_edge(&mut empty));
    assert_eq!(outcome, LocalReadyEdgeOutcome::EmptyParticipants);
    assert_eq!(driver.chain().command_chain().len(), 0);
    let e = driver.push_frame(FrameInput::tick(100));
    assert_eq!(e.game_state, state::STATE_3);
    assert_eq!(e.game_ms, 0);
    assert_eq!(driver.chain().chain_routes().len(), 1);

    // 误配：短载荷 3B<4B → ParseError 不回调。
    driver.act(|chain, _| {
        chain.push_command_record(ChainRecord::new(0x1c, vec![1, 0, 0], 0, false));
    });
    let short = driver.push_frame(FrameInput::tick(125));
    assert_eq!(short.game_state, state::STATE_3);
    assert_eq!(short.game_ms, 0);
    let route = *driver.chain().chain_routes().last().unwrap();
    assert_eq!(route.frame, 0x1c);
    assert_eq!(route.outcome, ChainRouteOutcome::ParseError { len: 3 });

    // 误配：kind!=1 → 转移表拒绝。
    driver.act(|chain, _| {
        chain.push_command_record(ChainRecord::new(
            0x1c,
            2u32.to_le_bytes().to_vec(),
            0,
            false,
        ));
    });
    let wrong_kind = driver.push_frame(FrameInput::tick(150));
    assert_eq!(wrong_kind.game_state, state::STATE_3);
    assert_eq!(wrong_kind.game_ms, 0);
    let route = *driver.chain().chain_routes().last().unwrap();
    assert_eq!(route.kind, Some(2));
    assert_eq!(route.outcome, ChainRouteOutcome::Playing { accepted: true });
    assert_eq!(route.state_before, state::STATE_3);
    assert_eq!(route.state_after, state::STATE_3);
    assert_eq!(driver.chain().chain_routes().len(), 3);

    // E-0344 事实 4：非本机完成先到，记录它的 pid 通知并等本机回执。
    let mut partial = LocalReadyEdge::before_local_report(
        client_stage::LOAD_READY_CHECK,
        Some(1),
        [
            LocalReadyParticipant::new(1, false),
            LocalReadyParticipant::new(2, false),
        ],
    );
    let mut notifications = Vec::new();
    let local_receipt = TcpW3gsPacket::PlayerLoaded { slot: 1 };
    let remote_receipt = TcpW3gsPacket::PlayerLoaded { slot: 2 };
    let outcome = driver.act(|chain, _| {
        assert_eq!(
            chain.receive_player_loaded(&mut partial, &local_receipt, |pid| {
                notifications.push(pid);
            }),
            None
        );
        chain.receive_player_loaded(&mut partial, &remote_receipt, |pid| notifications.push(pid))
    });
    assert_eq!(
        outcome,
        Some(LocalReadyEdgeOutcome::Waiting { ready: 1, total: 2 })
    );
    assert_eq!(notifications, [2]);
    assert_eq!(driver.chain().command_chain().len(), 0);
    let p = driver.push_frame(FrameInput::tick(175));
    assert_eq!(p.game_state, state::STATE_3);
    assert_eq!(p.game_ms, 0);
    assert_eq!(driver.chain().chain_routes().len(), 3);

    // 全员完成：恰一次入队（4B 参数 1）→ 3→4；重复完成不再入队。
    let outcome = driver.act(|chain, _| {
        let slot = chain.world().session.local_slot_0610;
        assert_eq!(
            chain.report_local_loading_complete(&mut partial, slot),
            Some(TcpW3gsPacket::GameLoadedSelf)
        );
        for ignored in [remote_receipt, TcpW3gsPacket::PlayerLoaded { slot: 9 }] {
            assert_eq!(
                chain.receive_player_loaded(&mut partial, &ignored, |pid| notifications.push(pid)),
                None
            );
        }
        chain.receive_player_loaded(&mut partial, &local_receipt, |pid| notifications.push(pid))
    });
    assert_eq!(outcome, Some(LocalReadyEdgeOutcome::Queued));
    assert_eq!(notifications, [2, 1]);
    assert_eq!(partial.stage_0130(), client_stage::ALL_LOADED_FIRED);
    assert_eq!(driver.chain().command_chain().len(), 1);
    let queued = &driver.chain().command_chain().records()[0];
    assert_eq!(queued.frame, GAME_READY_FRAME);
    assert_eq!(queued.data, GAME_READY_PARAM.to_le_bytes().to_vec());
    let duplicate = driver.act(|chain, _| chain.consume_local_ready_edge(&mut partial));
    assert_eq!(duplicate, LocalReadyEdgeOutcome::AlreadyFired);
    assert_eq!(driver.chain().command_chain().len(), 1, "重复完成不再入队");

    driver.chain_mut().register_tick_handlers();
    let opened = driver.push_frame(FrameInput::tick(200));
    assert_eq!(opened.game_state, state::PLAYING);
    assert_eq!(opened.game_ms, 0, "开门帧不补算旧时间");
    assert_eq!(driver.chain().command_chain().len(), 0);
    assert_eq!(driver.chain().chain_routes().len(), 4);
    let route = *driver.chain().chain_routes().last().unwrap();
    assert_eq!(route.frame, 0x1c);
    assert_eq!(route.kind, Some(1));
    assert_eq!(route.outcome, ChainRouteOutcome::Playing { accepted: true });
    assert_eq!(route.state_before, state::STATE_3);
    assert_eq!(route.state_after, state::PLAYING);

    // 已触发后的重复完成边沿：不入队、不产新站路由。
    let duplicate = driver.act(|chain, _| chain.consume_local_ready_edge(&mut partial));
    assert_eq!(duplicate, LocalReadyEdgeOutcome::AlreadyFired);
    assert_eq!(driver.chain().command_chain().len(), 0);

    // 后续 GameTick：走时门开，受信用/调度合同约束（显式 handlers=诊断输入，
    // E-0231 事实B/E-0342 事实B2）。
    let journal_start = driver.chain().ticks().journal().len();
    let running = driver.push_frame(FrameInput::tick(225));
    assert_eq!(running.game_state, state::PLAYING);
    assert!(running.game_ms > 0, "PLAYING 后走时门开");
    let game_ticks = running.drive.unwrap().cause.game_ticks;
    assert!(game_ticks > 0, "PLAYING 后 GameTick 由信用/调度合同驱动");
    let closed_timer_taps = driver.chain().ticks().journal()[journal_start..]
        .iter()
        .filter(|entry| matches!(entry.op, JournalOp::TimerDomainTap { gate_open: false }))
        .count();
    assert_eq!(closed_timer_taps, game_ticks as usize);
    assert_eq!(driver.chain().chain_routes().len(), 4, "重复完成不计新路由");
    eprintln!(
        "DOTA-LOCAL-READY-EDGE origin=direct slot=1 state={} game_ms={} game_ticks={} closed_timer_taps={closed_timer_taps}",
        war3::netsession::state_name(running.game_state),
        running.game_ms,
        game_ticks,
    );
}

fn complete_custom_loading(launch: &mut WorldLaunch) -> i32 {
    let mut early = war3::glue::loadingpump::LoadingScreenRt::new(0.0);
    early.bind_completion_slot(0);
    assert!(!early.continue_local_loading());
    assert!(early.take_completion_report().is_none());
    let mut screen = launch.local_loading.as_ref().unwrap().headless_screen(&launch.driver);
    assert!(screen.take_completion_report().is_none());
    assert!(screen.continue_local_loading());
    let slot = screen.take_completion_report().unwrap();
    assert!(!screen.continue_local_loading());
    assert!(screen.take_completion_report().is_none());
    assert!(!launch.submit_loading_completion(slot + 1));
    assert!(launch.submit_loading_completion(slot));
    slot
}

/// E-0342 M/O. Build and dispatch both captured entry variants from the installed resources.
mod local_ready_product_entries_three_maps {
    use super::super::super::local_match::{DeclaredUsers, SetupError};
    use super::*;

    fn captured_dota_field(menu: bool, field: &str) -> Vec<u8> {
        let log = include_str!("../../../../../evidence/experiments/e0342o-dota-local-start.jsonl");
        let sample = if menu { "menu-space" } else { "loadfile-space" };
        let start = format!("\"sample\":\"{sample}\"");
        let (_, sample) = log.split_once(&start).unwrap();
        let sample = sample.split("{\"sample\":").next().unwrap();
        let key = format!("\"{field}\":\"");
        let (_, value) = sample.split_once(&key).unwrap();
        let (hex, _) = value.split_once('"').unwrap();
        assert_eq!(hex.len() % 2, 0);
        (0..hex.len()).step_by(2)
            .map(|offset| u8::from_str_radix(&hex[offset..offset + 2], 16).unwrap())
            .collect()
    }

    fn captured_dota_create(menu: bool) -> Vec<u8> { captured_dota_field(menu, "payload") }

    fn captured_dota_band(menu: bool) -> Vec<u8> {
        // The series includes band fields before the 97 byte setup is published.
        let log = include_str!("../../../../../evidence/experiments/e0342o-dota-local-start.jsonl");
        let sample = if menu { "menu-space" } else { "loadfile-space" };
        let start = format!("\"sample\":\"{sample}\"");
        let (_, sample) = log.split_once(&start).unwrap();
        let sample = sample.split("{\"sample\":").next().unwrap();
        let hex = sample.split("\"band\":\"").skip(1)
            .filter_map(|tail| tail.split_once('"').map(|(value, _)| value))
            .find(|value| value.len() == 194).unwrap();
        (0..hex.len()).step_by(2)
            .map(|offset| u8::from_str_radix(&hex[offset..offset + 2], 16).unwrap())
            .collect()
    }
    #[test]
    fn booty_bay() {
        check_entries(
            Some("war3.mpq"),
            "(2)BootyBay.w3m",
            &["6955c5d27403e8cf82c7b8d14d872395cab21fc8768583d5cac344dfc0cd1b0d"],
            &[0, 1],
            None,
        );
    }
    #[test]
    fn lost_temple() {
        check_entries(
            Some("War3x.mpq"),
            "(4)LostTemple.w3m",
            &["fc476d972232a61c47f3055da86c2ef65456d7c6cb8e4ab6d81e1551cfc3e7ca"],
            &[0, 1, 2, 3],
            Some(SetupError::UnsupportedLayout),
        );
    }
    #[test]
    fn dota() {
        check_entries(
            None,
            "DotA v6.83d.w3x",
            &DOTA_SHA256,
            &[1, 2, 3, 4, 5, 7, 8, 9, 10, 11],
            None,
        );
    }
    #[test]
    fn missing_map_is_a_resource_error() {
        let root =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
        let result = LocalMatchSetup::load(&root, "missing-local-ready-fixture.w3x", None);
        let Err(error) = result else {
            panic!("unexpected setup for missing map");
        };
        assert_eq!(error.code(), "resource-error");
        assert!(!error.detail().is_empty());
    }

    #[test]
    fn declared_users_reject_invalid_fields_and_preserve_order() {
        let user = |id| war3::mapload::w3i::W3iPlayer {
            fields_a: [id, Some(1), None, None],
            name: Vec::new(),
            fields_e: [None; 2],
            fields_g: [None; 2],
        };
        let rows = [user(Some(11)), user(Some(1))];
        assert_eq!(
            DeclaredUsers::read(Some(2), &rows, true).unwrap().ids,
            [11, 1]
        );
        for count in [None, Some(1), Some(3)] {
            assert!(matches!(
                DeclaredUsers::read(count, &rows, false),
                Err(SetupError::InvalidData(_))
            ));
        }
        for id in [None, Some(1), Some(12), Some(u32::MAX)] {
            let bad = [user(Some(1)), user(id)];
            assert!(matches!(
                DeclaredUsers::read(Some(2), &bad, true),
                Err(SetupError::InvalidData(_))
            ));
        }
        let mut computer = user(Some(0));
        computer.fields_a[1] = Some(2);
        assert_eq!(
            DeclaredUsers::read(Some(1), &[computer], false),
            Err(SetupError::NonstandardSlots)
        );
    }

    fn check_entries(
        archive: Option<&str>,
        name: &str,
        expected_hashes: &[&str],
        expected_ids: &[u8],
        rejection: Option<SetupError>,
    ) {
        use war3::frame_driver::FrameInput;
        use war3::glue::teamsetup::AdvancedOptionsState;
        use war3::glue::w3gs::{decode_slot_data, parse_stat_string_encoded};
        use war3::jass::slot_kind;
        use war3::loader::installroot::{hex_lower, Sha256};
        use war3::mpq::{crypt::CryptTable, Archive};
        use war3::netsession::state;
        use war3::script_runtime::stream_vm::{NativeBridge, Slot};
        use war3::world_entry::ChainPhase;

        let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
        let install = corpus.join("WarcraftIIIFrozenThrone");
        let require_corpus = std::env::var("WAR3_REQUIRE_DOTA_CORPUS").as_deref() == Ok("1");
        if install_root_missing(&install).is_some() {
            assert!(!require_corpus, "missing baseline install");
            return;
        }
        // Retain the original requested path inside a separate install root.
        struct TestInstall(PathBuf);
        impl Drop for TestInstall {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let root = TestInstall(
            corpus
                .join("../.local")
                .join(format!("local-ready-{name}-{}", std::process::id())),
        );
        let root = &root.0;
        let maps = root.join("Maps/Corpus");
        std::fs::create_dir_all(&maps).unwrap();
        for name in [
            "Game.dll",
            "war3.mpq",
            "War3x.mpq",
            "War3xLocal.mpq",
            "War3Patch.mpq",
        ] {
            std::fs::hard_link(install.join(name), root.join(name)).unwrap();
        }
        let extract = |archive: &str, name: &str| {
            let bytes = Archive::open(&install.join(archive))
                .unwrap()
                .read_file(&CryptTable::new(), name.as_bytes())
                .unwrap();
            let path = maps.join(name);
            std::fs::write(&path, bytes).unwrap();
            path
        };

        let map = match archive {
            Some(source) => extract(source, name),
            None => {
                let path = corpus.join(name);
                if !path.is_file() {
                    assert!(!require_corpus, "missing {name}");
                    return;
                }
                let target = maps.join(name);
                std::fs::hard_link(path, &target).unwrap();
                target
            }
        };
        let hash = sha256_file(&map).unwrap();
        assert!(
            expected_hashes.contains(&hash.as_str()),
            "unexpected map identity: {name} SHA-256={hash}"
        );
        use war3::mapload::{parse_w3i_info, MapArchive, W3I_SEGMENTS_FULL};
        let raw = MapArchive::open(&map)
            .unwrap()
            .read(b"war3map.w3i")
            .unwrap();
        let info = parse_w3i_info(&raw, W3I_SEGMENTS_FULL).unwrap();
        let players = &info.segments.players;
        let declared = DeclaredUsers::read(
            players.count,
            &players.items,
            info.has_custom_loading_screen(),
        )
        .unwrap();
        assert_eq!(declared.ids, expected_ids);
        let custom = archive.is_none();
        assert_eq!(declared.custom_screen, custom);
        // E-0342 M/O. A missing resource must never pass as a known setup limitation.
        let supported = rejection.is_none();
        for menu in [true, false] {
            let handoff = menu.then(|| PlayHandoff {
                request: PlayRequest {
                    map_path: map.clone(),
                    flags: PLAY_REQUEST_GATE_BIT,
                    game_type_flags: 0,
                },
                adv_flags: AdvancedOptionsState::for_skirmish().pack_flags(),
                multiplayer: false,
            });
            let mut stepper = WorldAssemblyStepper::new(
                Args::default(),
                root.clone(),
                map.display().to_string(),
                handoff.clone(),
                true,
            );
            assert!(matches!(
                stepper.step().unwrap(),
                WorldAssemblyStep::InProgress {
                    stage: "session",
                    ..
                }
            ));
            assert_eq!(
                stepper.local_match_rejection,
                rejection,
                "map={} menu={menu}",
                map.display()
            );
            assert_eq!(
                stepper.local_match.is_some(),
                supported,
                "map={} menu={menu}",
                map.display()
            );
            if supported {
                let setup = stepper.local_match.as_ref().unwrap();
                let (_, _, create) = setup.create().unwrap();
                assert_eq!(create.frame, 0x10);
                assert_eq!(create.data.len(), 142);
                if custom {
                    assert_eq!(create.data, captured_dota_create(menu));
                } else {
                    let mut hash = Sha256::new();
                    hash.update(&create.data);
                    assert_eq!(
                        hex_lower(&hash.finalize()),
                        if menu {
                            "cc8807dc68553dbfdc3ce0343a10fa35d02f466e35e3cd5ea0c7344ab191f24a"
                        } else {
                            "1d52e2724c5418b56da99ab7bdaf1430fce2be5414cd188e9f27f41bb0237d4b"
                        }
                    );
                }
            }
            for expected in [
                "hud",
                "terrain-overlay",
                "water",
                "geoset",
                "cliff-splat",
                "scene-domains",
                "world-scene",
                "script-bootstrap",
            ] {
                let WorldAssemblyStep::InProgress { stage, .. } = stepper.step().unwrap() else {
                    panic!(
                        "premature Ready before {expected}: map={} menu={menu}",
                        map.display()
                    );
                };
                assert_eq!(stage, expected, "map={} menu={menu}", map.display());
            }
            let WorldAssemblyStep::Ready(mut launch) = stepper.step().unwrap() else {
                panic!("expected Ready: map={} menu={menu}", map.display());
            };
            let driver = &mut launch.driver;
            assert_eq!(driver.chain().chain_phase(), ChainPhase::WorldInitialized);
            if custom {
                let exec = driver.chain_mut().script_exec_mut().unwrap();
                let (&tavern, _) = exec
                    .core
                    .units()
                    .iter()
                    .find(|(_, unit)| !unit.removed && unit.unit_id == i32::from_be_bytes(*b"n008"))
                    .expect("map main created tavern n008");
                let name = exec
                    .core
                    .try_call(
                        "GetUnitName",
                        &[Slot {
                            kind: slot_kind::HANDLE,
                            value: tavern,
                        }],
                    )
                    .expect("product assembly supplied the unit Profile");
                assert_eq!(
                    exec.core.runtime_string_text(name.value).as_deref(),
                    Some("Intelligence (Sentinel - 1)")
                );
            }
            let before = driver.push_frame(FrameInput::tick(0));
            assert_eq!(before.game_ms, 0);
            if !supported {
                assert!(launch.local_loading.is_none());
                assert_eq!(before.game_state, state::NONE);
                assert!(driver.chain().chain_routes().is_empty());
                assert_eq!(driver.push_frame(FrameInput::tick(25)).game_ms, 0);
                assert!(!launch.submit_loading_completion(0));
                assert_eq!(launch.driver.chain().command_chain().len(), 0);
                continue;
            }

            assert_eq!(before.game_state, state::STATE_3);
            assert_eq!(driver.chain().world_start_requests(), 0);
            let session = &driver.chain().world().session;
            assert_eq!(session.local_slot_0610, 0);
            assert_eq!(driver.chain().script_local_player_slot(), i32::from(expected_ids[0]));
            let record = session.record(0).unwrap();
            let net_slot = if custom { 1 } else { 0x80 };
            assert_eq!(record.net_slot_02dc, net_slot);
            let descriptor: Vec<u8> = record
                .descriptor_013c
                .iter()
                .flat_map(|word| word.to_le_bytes())
                .collect();
            let cstr = |bytes: &[u8]| {
                bytes
                    .iter()
                    .position(|&byte| byte == 0)
                    .unwrap_or(bytes.len())
            };
            let stats = &descriptor[0x30..0xb0];
            let stats = parse_stat_string_encoded(&stats[..cstr(stats)]).unwrap();
            assert_eq!(stats.speed, 2);
            assert_eq!(stats.adv_flags, if menu { 0x648 } else { 0x0200_8000 });
            assert_eq!(stats.map_path, format!(r"Maps\Corpus\{name}"));
            assert_eq!(stats.creator, "WorldEdit");
            let setup = record.setup_band().unwrap();
            let (records, _, _) = decode_slot_data(setup).unwrap();
            if custom {
                assert_eq!(&descriptor[0xb0..], &[12, 0, 0, 0, 1, 0, 0, 0]);
                assert_eq!(setup.len(), 97);
                let band = captured_dota_band(menu);
                assert_eq!(&setup[..91], &band[..91]);
                assert_eq!(&setup[95..], &band[95..]);
            } else {
            assert_eq!([stats.map_width, stats.map_height], [160, 72]);
            assert_eq!(stats.map_crc, 0x5eed_be43);
            assert_eq!(
                stats.map_sha1.unwrap(),
                [
                    0x97, 0x06, 0xfd, 0x63, 0x46, 0x47, 0x7c, 0x17, 0xde, 0xdf, 0x2c, 0x19, 0xe4,
                    0xa6, 0x09, 0xc5, 0x5c, 0x38, 0xe6, 0x4c,
                ]
            );
            assert_eq!(&descriptor[0xb0..], &[12, 0, 0, 0, 9, 0, 0, 0]);
            assert_eq!(setup.len(), 25);
            assert_eq!(&setup[23..], &[0, 2]);
            assert_eq!(records[0].encode(), [1, 100, 2, 0, 0, 0, 0x60, 1, 100]);
            assert_eq!(records[1].encode(), [0, 100, 2, 1, 1, 1, 0x60, 1, 100]);
            }
            let band = driver.chain().slot_record_band().unwrap();
            assert_eq!(band.records, records);
            assert!(band.slots.iter().copied().eq(expected_ids.iter().map(|&id| i32::from(id))));
            assert_eq!(band.player_lookup.get(&1), Some(&net_slot));

            let slot = if custom {
                complete_custom_loading(&mut launch)
            } else {
                let slot = LocalMatchLoading::synchronous_report(driver).unwrap();
                assert!(!launch.submit_loading_completion(1));
                assert!(launch.local_loading.is_some());
                assert_eq!(launch.driver.chain().command_chain().len(), 0);
                assert!(launch.submit_loading_completion(slot));
                slot
            };
            assert!(launch.local_loading.is_none());
            assert!(!launch.submit_loading_completion(slot));
            let driver = &mut launch.driver;
            let records = driver.chain().command_chain().records();
            assert_eq!(records.len(), 1);
            assert_eq!(records[0].frame, 0x1c);
            let ready = driver.push_frame(FrameInput::tick(0));
            assert_eq!(ready.chain_phase_after, ChainPhase::Playing);
            assert_eq!(ready.game_state, state::PLAYING);
            assert_eq!(ready.game_ms, 0);
            assert!(driver.push_frame(FrameInput::tick(25)).game_ms > 0);
            assert_eq!(
                driver
                    .chain()
                    .chain_routes()
                    .iter()
                    .filter(|route| route.frame == 0x1c)
                    .count(),
                1
            );

            let mut sync = launch_world(
                &Args::default(),
                root,
                map.to_str().unwrap(),
                handoff,
                false,
            )
            .expect("synchronous local entry");
            if custom {
                complete_custom_loading(&mut sync);
            } else {
                assert!(sync.local_loading.is_none());
            }
            assert_eq!(sync.driver.chain().command_chain().len(), 1);
            let first = sync.driver.push_frame(FrameInput::tick(0));
            assert_eq!(first.game_state, state::PLAYING);
            assert_eq!(first.game_ms, 0);
            assert!(sync.driver.push_frame(FrameInput::tick(25)).game_ms > 0);
        }
    }
}
/// E-0328 真图普通模式：15s 的 R02 启动 OL，OL 到期后由 IU2 自然触发 ZG。
#[test]
fn dota_local_ready_natural_first_wave() {
    use super::super::frame_run::{push_frame_audited, Tally};
    use war3::frame_driver::FrameInput;
    use war3::jass::slot_kind;
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};
    use war3::world_runtime::spell::issue_core::CtorKind;
    use war3::world_runtime::unit_orders::ORDER_ATTACK;

    // Effective UnitBalance.HP rows from the pinned DotA archive.
    let lane_life = |id: [u8; 4]| match &id {
        b"ugho" | b"esen" => Some(550.0),
        b"u001" | b"e00V" => Some(700.0),
        b"unec" | b"edry" => Some(300.0),
        b"u002" | b"e00W" => Some(475.0),
        _ => None,
    };
    let is_lane_creep = |owner, id: [u8; 4]| {
        matches!(owner, 0 | 6) && lane_life(id).is_some()
    };

    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    let root = corpus.join("WarcraftIIIFrozenThrone");
    let map = corpus.join("DotA v6.83d.w3x");
    if let Some(missing) = install_root_missing(&root)
        .or_else(|| (!map.is_file()).then(|| map.display().to_string()))
    {
        assert_ne!(std::env::var("WAR3_REQUIRE_DOTA_CORPUS").as_deref(), Ok("1"), "{missing}");
        eprintln!("skip-with-reason: missing {missing}");
        return;
    }
    assert_dota_identity(&map);
    let mut launch = launch_world(&Args::default(), &root, map.to_str().unwrap(), None, true)
        .expect("formal DotA map assembly");
    let chain = launch.driver.chain();
    assert_eq!(chain.gameplay_constant("DefenseArmor", 0), Some(0.06));
    assert_eq!(chain.gameplay_constant("DamageBonusNormal", 2), Some(1.25));
    assert_eq!(chain.gameplay_constant("Missing", 0), Some(0.0));
    launch.driver.push_frame(FrameInput::tick(0));
    complete_custom_loading(&mut launch);
    let mut tally = Tally::default();
    let mut seen_timer = false;
    let mut next_sample = 15_000;
    let mut spawn_positions = std::collections::BTreeMap::new();
    for ts in (25..=190_000).step_by(25) {
        push_frame_audited(&mut launch.driver, FrameInput::tick(ts), &mut tally);
        let game_ms = launch.driver.reports().last().unwrap().game_ms;
        if game_ms < next_sample {
            continue;
        }
        let chain = launch.driver.chain_mut();
        let lane = chain.script_exec_mut().unwrap();
        let ol = lane.global("OL").unwrap().value;
        let started = lane.core.timers().get(&ol).is_some_and(|t| t.started);
        if started && !seen_timer {
            eprintln!("DOTA-COUNTDOWN started clock={game_ms} handle={ol}");
            seen_timer = true;
        }
        let units = chain.world_state().script_units;
        let lane_creeps = units.units.iter().filter(|unit| is_lane_creep(unit.owner, unit.obj_id)).count();
        eprintln!("DOTA-WAVE clock={game_ms} candidates={lane_creeps}");
        if game_ms < 107_000 && lane_creeps != 0 {
            let core = &chain.script_exec_mut().unwrap().core;
            for (&handle, unit) in core.units() {
                if !unit.removed && is_lane_creep(unit.owner, unit.unit_id.to_be_bytes()) {
                    spawn_positions.entry(handle).or_insert_with(|| core.unit_position(handle).unwrap());
                }
            }
        }
        if (!started && game_ms >= 16_000) || game_ms >= 107_000 {
            use war3::script_runtime::tick_exec::TriggerJournalOp;
            let lane = chain.script_exec_mut().unwrap();
            let mut errors = std::collections::BTreeSet::new();
            for entry in lane.core.trigger_journal() {
                match &entry.op {
                    TriggerJournalOp::ConditionRun { entry, outcome: Err(e), .. }
                    | TriggerJournalOp::ActionRun { entry, outcome: Err(e) } => {
                        errors.insert(format!("{entry:#x} {e:?}"));
                    }
                    _ => {}
                }
            }
            assert!(started, "R02 did not start OL at 15s: OL={ol}, failures={errors:?}");
            assert!(errors.is_empty(), "first wave callbacks: {errors:?}");
            let destinations = ["BI", "CI", "DI"].map(|name| {
                let handle = lane.global(name).unwrap().value;
                let location = &lane.core.locations()[&handle];
                (location.x, location.y)
            });
            assert_eq!(lane_creeps, 24, "first wave of lane units");
            assert_eq!(spawn_positions.len(), 24, "positions sampled at first spawn");
            let mut marching = Vec::new();
            for (&handle, unit) in lane.core.units() {
                let id = unit.unit_id.to_be_bytes();
                if !unit.removed && is_lane_creep(unit.owner, id) {
                    let expected_life = lane_life(id).unwrap();
                    assert_eq!(unit.states.get(&0), Some(&expected_life), "creep {handle:#x} life");
                    assert_eq!(unit.states.get(&1), Some(&expected_life), "creep {handle:#x} max life");
                    let order = unit.point_orders.first()
                        .unwrap_or_else(|| panic!("creep {handle:#x} did not receive a point order"));
                    assert_eq!(order.order_id, ORDER_ATTACK);
                    assert_eq!(order.kind, CtorKind::Target);
                    assert_eq!(order.widget, None);
                    assert!(destinations.contains(&order.point.unwrap()), "{handle:#x}: {order:?}");
                    let pos = lane.core.unit_position(handle).unwrap();
                    assert_ne!(pos, spawn_positions[&handle], "creep {handle:#x} never left spawn");
                    marching.push(lane.core.world_entity_of(handle).unwrap());
                }
            }
            for entity in marching {
                let order = chain.unit_commands_ref().order_of(entity.get()).unwrap();
                assert_eq!(order.current_id, ORDER_ATTACK, "creep {entity:?}");
            }
            let real = |value: f32| Slot { kind: slot_kind::REAL, value: value.to_bits() as i32 };
            let integer = |value| Slot { kind: slot_kind::INTEGER, value };
            let spawn_with_handicap = |chain: &mut war3::world_entry::WorldEntryChain| {
                let core = &mut chain.script_exec_mut().unwrap().core;
                let player = core.try_call("Player", &[integer(1)]).unwrap();
                core.try_call("SetPlayerHandicap", &[player, real(1.5)]).unwrap();
                let handle = core.try_call("CreateUnit", &[
                    player, integer(i32::from_be_bytes(*b"u002")), real(0.0), real(0.0), real(0.0),
                ]).unwrap().value;
                let unit = &core.units()[&handle];
                assert_eq!(unit.states.get(&0), Some(&713.0));
                assert_eq!(unit.states.get(&1), Some(&713.0));
            };
            spawn_with_handicap(chain);
            chain.install_script_lane(Vec::new(), Vec::new()).unwrap();
            spawn_with_handicap(chain);
            eprintln!("DOTA-WAVE-LIFE clock={game_ms} units=24 handicap=1.5 expected=713");
            return;
        }
        next_sample = match next_sample {
            15_000 => 16_000,
            16_000 => 105_000,
            _ => next_sample + 1000,
        };
    }
    panic!("formal session clock did not reach first wave");
}
