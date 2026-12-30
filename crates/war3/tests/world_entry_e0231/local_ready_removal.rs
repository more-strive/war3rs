//! LOCAL-READY-REMOVAL-W（2026-12-30）：E-0344 事实3/4、E-0341 事实㊴。
//! 验收向量来自 e0344-local-player-chain.txt 的谓词/原版站点与已登记伪码，
//! 摘要 sha256 钉在本件。消费窗零 REA job；测试 hooks 只审计调用边界，
//! 不把流、辅助索引或 FUN_6f85bf40 的内部实现当作已经还原。

use super::{common, mk_chain, FullHost};
use war3::glue::w3gs::TcpW3gsPacket;
use war3::netsession::{state, DESCRIPTOR_DWORDS};
use war3::world_entry::local_ready::removal::{
    ParticipantRemovalHooks, ParticipantRemovalInput, ParticipantRemovalOutcome, PlayerLeftNotice,
};
use war3::world_entry::local_ready::{
    LocalReadyEdge, LocalReadyEdgeOutcome, LocalReadyParticipant,
};
use war3::world_entry::ChainRouteOutcome;

#[derive(Debug, PartialEq, Eq)]
enum Call {
    Release(u8, u32),
    Indexes(u8, bool),
    Notice(PlayerLeftNotice),
    Refresh(i32),
}

#[derive(Default)]
struct Hooks {
    calls: Vec<Call>,
    refreshed_stage: Option<i32>,
}

impl ParticipantRemovalHooks for Hooks {
    fn release_stream_and_lag(&mut self, pid: u8, lag_argument: u32) {
        self.calls.push(Call::Release(pid, lag_argument));
    }

    fn remove_record_indexes(&mut self, pid: u8, remove_start_player: bool) {
        self.calls.push(Call::Indexes(pid, remove_start_player));
    }

    fn notify_player_left(&mut self, notice: PlayerLeftNotice) {
        self.calls.push(Call::Notice(notice));
    }

    fn refresh_session_6f85bf40(&mut self, stage: &mut i32) {
        self.calls.push(Call::Refresh(*stage));
        if let Some(updated) = self.refreshed_stage {
            *stage = updated;
        }
    }
}

fn removal(pid: u8) -> ParticipantRemovalInput {
    ParticipantRemovalInput {
        player_byte: pid,
        player_number_0044: 0x1234_5678,
        lag_argument: 0xaabb_ccdd,
        argument: 0xfedc_ba98,
        game_id: 0x8765_4321,
        session_0160: 0,
    }
}

#[test]
fn evidence_pins_removal_predicates_and_tail_order() {
    let summary = include_str!("../../../../evidence/summaries/e0344-local-player-chain.txt")
        .replace("\r\n", "\n");
    let sha = common::sha256(summary.as_bytes())
        .map(|byte| format!("{byte:02x}"))
        .join("");
    assert_eq!(
        sha,
        "5cc4f94a88e558b2faf64701be4f6356c043430ca9acc28c44836c3bcf7c3d43"
    );
    for pin in [
        "RESULT predicates_fail=0 station_fail=0",
        "gate_0x148_0x160=OK",
        "state_lt6_startplayer=OK",
        "recheck_6f859e60=OK",
        "0x6f86211f 3bb748010000 OK",
        "0x6f862127 83bf6001000000 OK",
        "0x6f862197 ff8f2c010000 OK",
        "0x6f86219d 83bf3001000006 OK",
        "0x6f8622a6 e8f5e6feff OK",
        "0x6f8622b8 e8839cffff OK",
        "0x6f8622bd 83bf3001000006 OK",
        "0x6f8622cb e8907bffff OK",
    ] {
        assert!(summary.contains(pin), "E-0344 missing pin: {pin}");
    }
}

#[test]
fn removing_last_unloaded_player_queues_once_and_frame_opens_clock() {
    let mut chain = mk_chain("removal_ready");
    let mut host = FullHost::default();
    chain.begin_world(&mut host, true, 0, 0).unwrap();
    assert!(chain
        .net_join(&mut host, 0, 1, true, &[0; DESCRIPTOR_DWORDS], 1, 7)
        .unwrap());
    assert!(chain.net_event_state3(&mut host, 0, 1).unwrap());
    let mut edge = LocalReadyEdge::before_local_report(
        6,
        Some(1),
        [
            LocalReadyParticipant::new(1, true),
            LocalReadyParticipant::new(2, true),
            LocalReadyParticipant::new(3, false),
        ],
    );
    let mut hooks = Hooks::default();
    assert_eq!(
        chain.remove_loading_participant(&mut edge, removal(3), &mut hooks),
        Some(ParticipantRemovalOutcome {
            ready_check: Some(LocalReadyEdgeOutcome::Queued),
        })
    );
    assert_eq!(edge.stage_0130(), 7);
    let records = chain.command_chain().records();
    assert_eq!(records.len(), 1);
    assert_eq!((records[0].frame, records[0].slot), (0x1c, 0x1c));
    assert_eq!(records[0].data, [1, 0, 0, 0]);
    assert!(records[0].pump_flag);
    // state7 的后续移除照常清理，但不能重复检查或再发 0x1c。
    assert_eq!(
        chain.remove_loading_participant(&mut edge, removal(2), &mut hooks),
        Some(ParticipantRemovalOutcome { ready_check: None })
    );
    assert_eq!(chain.command_chain().records().len(), 1);
    chain.frame(&mut host, 0).unwrap();
    let route = chain.chain_routes().last().unwrap();
    assert_eq!(route.frame, 0x1c);
    assert_eq!(route.state_before, state::STATE_3);
    assert_eq!(route.state_after, state::PLAYING);
    assert_eq!(route.outcome, ChainRouteOutcome::Playing { accepted: true });
    assert!(chain.world().clock_gate_open());
    assert!(chain.command_chain().is_empty());
    let routes = chain.chain_routes().len();
    chain.frame(&mut host, 25).unwrap();
    assert_eq!(chain.chain_routes().len(), routes);
    assert!(chain.ticks().clock.game_ms_1c70 > 0);
}

#[test]
fn removal_waits_for_remaining_players_and_empty_chain_never_queues() {
    let mut chain = mk_chain("removal_wait_empty");
    let mut edge = LocalReadyEdge::at_load_check_station([
        LocalReadyParticipant::new(1, true),
        LocalReadyParticipant::new(2, false),
        LocalReadyParticipant::new(3, false),
    ]);
    let mut hooks = Hooks::default();
    for (pid, expected) in [
        (3, LocalReadyEdgeOutcome::Waiting { ready: 1, total: 2 }),
        (1, LocalReadyEdgeOutcome::Waiting { ready: 0, total: 1 }),
        (2, LocalReadyEdgeOutcome::EmptyParticipants),
    ] {
        assert_eq!(
            chain
                .remove_loading_participant(&mut edge, removal(pid), &mut hooks)
                .unwrap()
                .ready_check,
            Some(expected)
        );
        assert_eq!(edge.stage_0130(), 6);
        assert!(chain.command_chain().is_empty());
    }
    assert!(edge.participants().is_empty());
    assert_eq!(
        chain.receive_player_loaded(&mut edge, &TcpW3gsPacket::PlayerLoaded { slot: 2 }, |_| {
            panic!("empty chain cannot accept late receipts")
        }),
        None
    );
    assert!(edge.participants().is_empty());
}

#[test]
fn local_record_and_session_0160_gate_notice_without_reordering_cleanup() {
    let mut chain = mk_chain("removal_notice");
    // 6f86211f/6f862127：非本机恒通知；本机仅 +0x160 为零时通知。
    for (local_pid, session_0160, notified) in [
        (Some(3), 0, true),
        (Some(3), 0x8000_0000, false),
        (Some(1), 0, true),
        (Some(1), 0x8000_0000, true),
    ] {
        let mut edge = LocalReadyEdge::before_local_report(
            6,
            local_pid,
            [LocalReadyParticipant::new(3, false)],
        );
        let mut hooks = Hooks::default();
        let input = ParticipantRemovalInput {
            session_0160,
            ..removal(3)
        };
        chain
            .remove_loading_participant(&mut edge, input, &mut hooks)
            .unwrap();
        let mut expected = vec![Call::Release(3, 0xaabb_ccdd), Call::Indexes(3, false)];
        if notified {
            expected.push(Call::Notice(PlayerLeftNotice {
                argument: 0xfedc_ba98,
                player_byte: 3,
                player_number_0044: 0x1234_5678,
                game_id: 0x8765_4321,
            }));
        }
        expected.push(Call::Refresh(6));
        assert_eq!(
            hooks.calls, expected,
            "local={local_pid:?}, +160={session_0160}"
        );
        assert!(chain.command_chain().is_empty());
        // 原体未清本机记录指针；即使该节点已摘链，报告仍使用原本机身份。
        assert_eq!(
            chain.report_local_loading_complete(&mut edge, 1),
            Some(TcpW3gsPacket::GameLoadedSelf)
        );
        assert_eq!(chain.report_local_loading_complete(&mut edge, 1), None);
    }
}

#[test]
fn start_player_gate_uses_entry_stage_but_ready_gate_uses_refreshed_stage() {
    let mut chain = mk_chain("removal_stages");
    for before in [4, 5, 6, 7] {
        for refreshed_stage in [None, Some(4), Some(5), Some(6), Some(7)] {
            let mut edge = LocalReadyEdge::before_local_report(
                before,
                None,
                [
                    LocalReadyParticipant::new(1, true),
                    LocalReadyParticipant::new(3, false),
                ],
            );
            let mut hooks = Hooks {
                refreshed_stage,
                ..Hooks::default()
            };
            let previous_records = chain.command_chain().records().len();
            let outcome = chain
                .remove_loading_participant(&mut edge, removal(3), &mut hooks)
                .unwrap();
            let check = refreshed_stage.unwrap_or(before) == 6;
            assert_eq!(hooks.calls[1], Call::Indexes(3, before < 6));
            assert_eq!(hooks.calls.last(), Some(&Call::Refresh(before)));
            assert_eq!(
                outcome.ready_check,
                check.then_some(LocalReadyEdgeOutcome::Queued)
            );
            assert_eq!(
                edge.stage_0130(),
                if check {
                    7
                } else {
                    refreshed_stage.unwrap_or(before)
                }
            );
            assert_eq!(
                chain.command_chain().records().len(),
                previous_records + usize::from(check),
                "6f8622bd tail gate: {before} -> {refreshed_stage:?}"
            );
        }
    }
}

#[test]
fn removal_keeps_chain_order_and_unknown_or_duplicate_pid_has_no_effects() {
    let mut chain = mk_chain("removal_identity");
    let mut edge = LocalReadyEdge::before_local_report(
        6,
        Some(1),
        (1..=5).map(|pid| LocalReadyParticipant::new(pid, false)),
    );
    assert!(chain.report_local_loading_complete(&mut edge, 1).is_some());
    let mut hooks = Hooks::default();
    let original = edge.clone();
    assert_eq!(
        chain.remove_loading_participant(&mut edge, removal(99), &mut hooks),
        None
    );
    assert_eq!(edge, original);
    assert!(hooks.calls.is_empty());
    for (pid, remaining) in [(1, vec![2, 3, 4, 5]), (3, vec![2, 4, 5]), (5, vec![2, 4])] {
        chain
            .remove_loading_participant(&mut edge, removal(pid), &mut hooks)
            .unwrap();
        assert_eq!(
            edge.participants()
                .iter()
                .map(|p| p.player_byte)
                .collect::<Vec<_>>(),
            remaining
        );
        let calls = hooks.calls.len();
        let snapshot = edge.clone();
        assert_eq!(
            chain.remove_loading_participant(&mut edge, removal(pid), &mut hooks),
            None
        );
        assert_eq!(edge, snapshot);
        assert_eq!(hooks.calls.len(), calls);
        assert_eq!(
            chain.receive_player_loaded(
                &mut edge,
                &TcpW3gsPacket::PlayerLoaded { slot: pid },
                |_| { panic!("removed record must not receive a late 0x18 notification") }
            ),
            None
        );
        assert_eq!(edge, snapshot);
    }
    assert!(chain.command_chain().is_empty());
    // 该体没有清本机记录身份或已发位；报告仍被既有幂等门拒绝。
    assert_eq!(chain.report_local_loading_complete(&mut edge, 1), None);
}

#[test]
fn receipts_and_removal_share_one_all_loaded_transition() {
    let mut chain = mk_chain("removal_receipts");
    let mut edge = LocalReadyEdge::before_local_report(
        6,
        Some(1),
        (1..=3).map(|pid| LocalReadyParticipant::new(pid, false)),
    );
    chain.report_local_loading_complete(&mut edge, 1).unwrap();
    let mut notified = Vec::new();
    assert_eq!(
        chain.receive_player_loaded(&mut edge, &TcpW3gsPacket::PlayerLoaded { slot: 1 }, |pid| {
            notified.push(pid)
        }),
        Some(LocalReadyEdgeOutcome::Waiting { ready: 1, total: 3 })
    );
    let mut hooks = Hooks::default();
    assert_eq!(
        chain
            .remove_loading_participant(&mut edge, removal(3), &mut hooks)
            .unwrap()
            .ready_check,
        Some(LocalReadyEdgeOutcome::Waiting { ready: 1, total: 2 })
    );
    assert_eq!(
        chain.receive_player_loaded(
            &mut edge,
            &TcpW3gsPacket::PlayerLoaded { slot: 3 },
            |_| panic!("late receipt")
        ),
        None
    );
    assert_eq!(
        chain.receive_player_loaded(&mut edge, &TcpW3gsPacket::PlayerLoaded { slot: 2 }, |pid| {
            notified.push(pid)
        }),
        Some(LocalReadyEdgeOutcome::Queued)
    );
    assert_eq!(notified, [1, 2]);
    assert_eq!(edge.stage_0130(), 7);
    assert_eq!(chain.command_chain().records().len(), 1);
    assert_eq!(
        chain.receive_player_loaded(
            &mut edge,
            &TcpW3gsPacket::PlayerLoaded { slot: 2 },
            |_| panic!("duplicate receipt")
        ),
        None
    );
    assert_eq!(
        chain
            .remove_loading_participant(&mut edge, removal(2), &mut hooks)
            .unwrap()
            .ready_check,
        None
    );
    assert_eq!(chain.command_chain().records().len(), 1);
}
