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
    assert_eq!(
        sha256_file(&map).unwrap(),
        "f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c"
    );

    let args = Args {
        local_slot: 1,
        ..Args::default()
    };
    let launch = launch_world(&args, &root, map.to_str().unwrap(), None, false)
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
    assert_eq!(
        sha256_file(&map).unwrap(),
        "f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c"
    );

    let args = Args {
        local_slot: 1,
        ..Args::default()
    };
    let launch = launch_world(&args, &root, map.to_str().unwrap(), None, false)
        .expect("config and main complete through product world assembly");
    let mut driver = launch.driver;
    let boot = driver.push_frame(FrameInput::tick(0));
    assert_eq!(boot.chain_phase_after, ChainPhase::WorldInitialized);
    assert_eq!(
        boot.game_state,
        state::NONE,
        "正式入口无真实供给，停在 NONE"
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

/// 验收②（正式供给未接的阻塞面）：BootyBay／LostTemple／DotA v6.83d 三图 ×
/// 菜单 Play／直接地图入口（`--map`＝原版 `-loadfile` 重建来源），产品正式
/// 路径（无 `--open-gate`、无手工投递）逐入口记录真实停点与第一个缺失输入。
#[test]
fn local_ready_product_entries_blocked_three_maps() {
    use war3::frame_driver::FrameInput;
    use war3::mpq::{crypt::CryptTable, Archive};
    use war3::netsession::state;
    use war3::world_entry::ChainPhase;

    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
    let root = corpus.join("WarcraftIIIFrozenThrone");
    if install_root_missing(&root).is_some() {
        assert_ne!(
            std::env::var("WAR3_REQUIRE_DOTA_CORPUS").as_deref(),
            Ok("1")
        );
        eprintln!("SKIP_ENV missing baseline install");
        return;
    }

    fn extract(archive_name: &str, inner: &str, tag: &str) -> Option<PathBuf> {
        let src = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../testdata/WarcraftIIIFrozenThrone")
            .join(archive_name);
        if !src.is_file() {
            eprintln!("SKIP_ENV 语料缺席：{archive_name}（{inner}）");
            return None;
        }
        let mut archive = Archive::open(&src).ok()?;
        let crypt = CryptTable::new();
        let bytes = archive.read_file(&crypt, inner.as_bytes()).ok()?;
        let tmp =
            std::env::temp_dir().join(format!("local_ready_{tag}_{}.w3m", std::process::id()));
        std::fs::write(&tmp, bytes).ok()?;
        Some(tmp)
    }

    let mut entries: Vec<(&str, PathBuf, Option<PathBuf>)> = Vec::new();
    if let Some(tmp) = extract("war3.mpq", "(2)BootyBay.w3m", "booty") {
        entries.push(("BootyBay", tmp.clone(), Some(tmp)));
    }
    if let Some(tmp) = extract("War3x.mpq", "(4)LostTemple.w3m", "losttemple") {
        entries.push(("LostTemple", tmp.clone(), Some(tmp)));
    }
    let dota = corpus.join("DotA v6.83d.w3x");
    if dota.is_file() {
        assert_eq!(
            sha256_file(&dota).unwrap(),
            "f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c"
        );
        entries.push(("DotA_v6.83d", dota, None));
    } else {
        assert_ne!(
            std::env::var("WAR3_REQUIRE_DOTA_CORPUS").as_deref(),
            Ok("1")
        );
    }

    for (name, map, cleanup) in entries {
        for (entry, menu) in [("MenuPlay", true), ("LoadFile", false)] {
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
                local_slot: 1,
                ..Args::default()
            };
            let launch = launch_world(&args, &root, map.to_str().unwrap(), handoff, false)
                .unwrap_or_else(|e| panic!("{name}/{entry} launch failed: {e:?}"));
            let mut driver = launch.driver;
            let boot = driver.push_frame(FrameInput::tick(0));
            assert_eq!(
                boot.chain_phase_after,
                ChainPhase::WorldInitialized,
                "{name}/{entry}"
            );
            assert_eq!(boot.game_state, state::NONE, "{name}/{entry}");
            assert_eq!(boot.game_ms, 0, "{name}/{entry}");
            for ts in (25..=1000).step_by(25) {
                let frame = driver.push_frame(FrameInput::tick(ts));
                assert_eq!(
                    frame.chain_phase_after,
                    ChainPhase::WorldInitialized,
                    "{name}/{entry}"
                );
                assert_eq!(frame.game_state, state::NONE, "{name}/{entry}");
                assert_eq!(frame.game_ms, 0, "{name}/{entry}");
                assert_eq!(frame.drive.unwrap().cause.game_ticks, 0, "{name}/{entry}");
            }
            assert!(driver.chain().chain_routes().is_empty(), "{name}/{entry}");
            assert_eq!(driver.chain().command_chain().len(), 0, "{name}/{entry}");
            eprintln!(
                "LOCAL-READY-PRODUCT-ENTRY map={name} entry={entry} phase=WorldInitialized state={} game_ms=0 game_ticks=0 routes=0 records=0 first_missing_input=GameStart0x1bRecordSource",
                war3::netsession::state_name(state::NONE)
            );
            drop(driver);
        }
        if let Some(tmp) = cleanup {
            let _ = std::fs::remove_file(tmp);
        }
    }
}
